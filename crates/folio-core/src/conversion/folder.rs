//! Publishing a conversion that makes several files as a new folder (spec 08,
//! "Saída em pasta").
//!
//! No pair makes a folder yet: until one does, only the tests use this.
#![cfg_attr(not(test), allow(dead_code))]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use super::Control;
use super::write::WriteFailure;
use crate::documents::Document;
use crate::integrity::{hidden_temp_dir, place_dir_with_suffix, publish_copy, rename_no_replace};
use crate::workspace::Workspace;
use crate::{Error, Result};

type WriteResult<T> = std::result::Result<T, WriteFailure>;

/// The `index`th (from 1) of `total` files as the number in its name: zeros
/// on the left so the files sort in order, at least two digits wide.
pub(crate) fn number(index: usize, total: usize) -> String {
    let width = total.to_string().len().max(2);
    format!("{index:0width$}")
}

/// A folder published in the workspace.
pub(crate) struct PublishedFolder {
    pub dir: PathBuf,
    /// The folder's files, in the order they were added.
    pub files: Vec<PathBuf>,
}

/// Adds the files of the folder being born in a temp directory.
pub(crate) struct FolderWriter<'a> {
    dir: PathBuf,
    names: Vec<OsString>,
    control: &'a Control,
}

impl FolderWriter<'_> {
    /// Creates the file `name` and lets `write` fill it, unless the
    /// conversion was cancelled.
    pub fn add_with(
        &mut self,
        name: &OsStr,
        write: impl FnOnce(&mut fs::File) -> io::Result<()>,
    ) -> WriteResult<()> {
        if self.control.is_cancelled() {
            return Err(WriteFailure::Cancelled);
        }
        let path = self.dir.join(name);
        write_file(&path, write).map_err(|e| WriteFailure::Publish(Error::io(&path, e)))?;
        self.names.push(name.to_os_string());
        Ok(())
    }

    /// Creates the file `name` with `bytes`.
    pub fn add(&mut self, name: &OsStr, bytes: &[u8]) -> WriteResult<()> {
        self.add_with(name, |file| file.write_all(bytes))
    }
}

fn write_file(path: &Path, write: impl FnOnce(&mut fs::File) -> io::Result<()>) -> io::Result<()> {
    let mut file = fs::File::create_new(path)?;
    write(&mut file)?;
    file.sync_all()
}

/// Lets `fill` write the files of a folder in a temp directory of `tmp_dir`,
/// then publishes it as `dest_dir/name` (with suffix on collision), whole and
/// without replacing anything. A failure or a cancel leaves nothing behind.
pub(crate) fn publish_folder(
    tmp_dir: &Path,
    dest_dir: &Path,
    name: &OsStr,
    control: &Control,
    fill: impl FnOnce(&mut FolderWriter) -> WriteResult<()>,
) -> WriteResult<PublishedFolder> {
    publish_folder_with(tmp_dir, dest_dir, name, control, fill, &rename_no_replace)
}

type Rename<'a> = &'a dyn Fn(&Path, &Path) -> Result<()>;

/// [`publish_folder`] publishing with `rename`.
fn publish_folder_with(
    tmp_dir: &Path,
    dest_dir: &Path,
    name: &OsStr,
    control: &Control,
    fill: impl FnOnce(&mut FolderWriter) -> WriteResult<()>,
    rename: Rename,
) -> WriteResult<PublishedFolder> {
    let io_error = |e| WriteFailure::Publish(Error::io(tmp_dir, e));
    let stage = TempDir::new_in(tmp_dir).map_err(io_error)?;
    let dir = stage.path().join("folder");
    fs::create_dir(&dir).map_err(io_error)?;
    let mut writer = FolderWriter {
        dir: dir.clone(),
        names: Vec::new(),
        control,
    };
    fill(&mut writer)?;
    if control.is_cancelled() {
        return Err(WriteFailure::Cancelled);
    }
    if writer.names.is_empty() {
        return Err(WriteFailure::Writer("the folder has no files".into()));
    }
    sync_dir(&dir).map_err(io_error)?;
    let to = place_folder(&dir, dest_dir, name, rename).map_err(WriteFailure::Publish)?;
    let files = writer.names.iter().map(|file| to.join(file)).collect();
    Ok(PublishedFolder { dir: to, files })
}

/// Makes the entries of `dir` durable, as the files in it already are.
fn sync_dir(dir: &Path) -> io::Result<()> {
    fs::File::open(dir)?.sync_all()
}

/// Moves `from` to `dest_dir/name`, or `name (1)`, `name (2)`... when taken.
/// When `dest_dir` is on another filesystem, the folder is copied there.
fn place_folder(from: &Path, dest_dir: &Path, name: &OsStr, rename: Rename) -> Result<PathBuf> {
    match place_dir_with_suffix(dest_dir, name, |to| rename(from, to)) {
        Err(error) if error.crosses_devices() => copy_folder(from, dest_dir, name, rename),
        placed => placed,
    }
}

/// Copies the folder `from` into a hidden temp folder inside `dest_dir`
/// (file by file, as a single file is), then publishes that one by rename.
/// The hidden folder is removed on any failure.
fn copy_folder(from: &Path, dest_dir: &Path, name: &OsStr, rename: Rename) -> Result<PathBuf> {
    let hidden = hidden_temp_dir(dest_dir)?;
    for entry in fs::read_dir(from).map_err(|e| Error::io(from, e))? {
        let entry = entry.map_err(|e| Error::io(from, e))?;
        publish_copy(&entry.path(), hidden.path(), &entry.file_name())?;
    }
    sync_dir(hidden.path()).map_err(|e| Error::io(hidden.path(), e))?;
    let to = place_dir_with_suffix(dest_dir, name, |to| rename(hidden.path(), to))?;
    // The hidden folder now lives at `to`: stop the guard from deleting it.
    drop(hidden.keep());
    Ok(to)
}

impl Workspace {
    /// [`publish_folder`] for the output of `original`: the folder is named
    /// as the original without its extension and born next to it (next to
    /// the link, for a symlink, spec 04).
    pub(super) fn publish_folder_of(
        &self,
        original: &Document,
        control: &Control,
        fill: impl FnOnce(&mut FolderWriter) -> WriteResult<()>,
    ) -> Result<PublishedFolder> {
        let full = original.path.resolve(self.root());
        let dir = full.parent().unwrap_or(self.root());
        let name = Path::new(original.path.file_name())
            .file_stem()
            .map_or_else(|| original.path.file_name().into(), OsStr::to_os_string);
        publish_folder(self.tmp_dir(), dir, &name, control, fill)
            .map_err(|failure| failure.into_error(original.id))
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::super::{Converted, Published};
    use super::*;
    use crate::documents::test_docs::write_doc;
    use crate::paths::RelativePath;
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str) -> Uuid {
        let path = write_doc(workspace, path, b"texto\n");
        workspace.index_file(&path).unwrap().unwrap().id
    }

    /// Converts `id` into a folder of `count` files, as a pair would.
    fn convert_to_folder(
        workspace: &Workspace,
        id: Uuid,
        count: usize,
        control: &Control,
    ) -> Result<Converted> {
        let (original, _, _) = workspace.open_valid(id)?;
        let folder = workspace.publish_folder_of(&original, control, |writer| {
            for index in 1..=count {
                let name = format!("Arq-{}.txt", number(index, count));
                writer.add(OsStr::new(&name), b"conteudo\n")?;
            }
            Ok(())
        })?;
        workspace.index_published(original, Published::Folder(folder))
    }

    fn names_in(workspace: &Workspace, dir: &str) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(workspace.root().join(dir))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn is_empty(dir: &Path) -> bool {
        fs::read_dir(dir).unwrap().next().is_none()
    }

    #[test]
    fn folder_name_is_original_stem() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Notas/Trabalho.txt");

        let converted = convert_to_folder(&workspace, id, 2, &Control::silent()).unwrap();

        assert_eq!(converted.folder.unwrap().display(), "Notas/Trabalho");
    }

    #[test]
    fn folder_name_gets_suffix_when_taken() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.txt");
        fs::create_dir(workspace.root().join("Trabalho")).unwrap();

        let converted = convert_to_folder(&workspace, id, 2, &Control::silent()).unwrap();

        assert_eq!(converted.folder.unwrap().display(), "Trabalho (1)");
        assert!(is_empty(&workspace.root().join("Trabalho")));
    }

    #[test]
    fn folder_name_with_dot_gets_suffix_at_the_end() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.v2.txt");
        fs::create_dir(workspace.root().join("Trabalho.v2")).unwrap();

        let converted = convert_to_folder(&workspace, id, 2, &Control::silent()).unwrap();

        assert_eq!(converted.folder.unwrap().display(), "Trabalho.v2 (1)");
    }

    fn dirs() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let (tmp, dest) = (root.path().join("tmp"), root.path().join("dest"));
        fs::create_dir(&tmp).unwrap();
        fs::create_dir(&dest).unwrap();
        (root, tmp, dest)
    }

    fn fill_two(writer: &mut FolderWriter) -> WriteResult<()> {
        writer.add(OsStr::new("01.txt"), b"a")?;
        writer.add(OsStr::new("02.txt"), b"b")
    }

    /// A rename that fails as across filesystems unless the folder is
    /// already inside `dest`.
    fn exdev_outside(dest: &Path) -> impl Fn(&Path, &Path) -> Result<()> {
        let dest = dest.to_path_buf();
        move |from, to| match from.starts_with(&dest) {
            true => rename_no_replace(from, to),
            false => Err(Error::io(to, io::ErrorKind::CrossesDevices)),
        }
    }

    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn folder_is_copied_when_destination_is_on_another_device() {
        let (_root, tmp, dest) = dirs();
        let rename = exdev_outside(&dest);

        let published = publish_folder_with(
            &tmp,
            &dest,
            OsStr::new("Trabalho"),
            &Control::silent(),
            fill_two,
            &rename,
        )
        .unwrap();

        assert_eq!(published.dir, dest.join("Trabalho"));
        assert_eq!(entries(&dest), ["Trabalho"]);
        assert_eq!(entries(&dest.join("Trabalho")), ["01.txt", "02.txt"]);
        assert_eq!(fs::read(dest.join("Trabalho/02.txt")).unwrap(), b"b");
        assert!(entries(&tmp).is_empty());
    }

    #[test]
    fn failed_copy_to_another_device_leaves_no_hidden_folder() {
        let (_root, tmp, dest) = dirs();
        let always = |_: &Path, to: &Path| Err(Error::io(to, io::ErrorKind::CrossesDevices));

        let result = publish_folder_with(
            &tmp,
            &dest,
            OsStr::new("Trabalho"),
            &Control::silent(),
            fill_two,
            &always,
        );

        assert!(matches!(result, Err(WriteFailure::Publish(_))));
        assert!(entries(&dest).is_empty());
        assert!(entries(&tmp).is_empty());
    }

    #[test]
    fn empty_output_publishes_no_folder() {
        let (_root, tmp, dest) = dirs();

        let result = publish_folder(
            &tmp,
            &dest,
            OsStr::new("Trabalho"),
            &Control::silent(),
            |_| Ok(()),
        );

        assert!(matches!(result, Err(WriteFailure::Writer(_))));
        assert!(entries(&dest).is_empty());
        assert!(entries(&tmp).is_empty());
    }

    #[test]
    fn document_is_the_first_file_that_is_a_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.txt");
        let (original, _, _) = workspace.open_valid(id).unwrap();
        let folder = workspace
            .publish_folder_of(&original, &Control::silent(), |writer| {
                writer.add(OsStr::new("01.bin"), b"a")?;
                writer.add(OsStr::new("02.txt"), b"b")
            })
            .unwrap();

        let converted = workspace
            .index_published(original, Published::Folder(folder))
            .unwrap();

        assert_eq!(converted.document.path.display(), "Trabalho/02.txt");
        assert_eq!(converted.folder.unwrap().display(), "Trabalho");
    }

    #[test]
    fn files_are_numbered_with_at_least_two_digits() {
        assert_eq!(number(1, 5), "01");
        assert_eq!(number(10, 10), "10");
    }

    #[test]
    fn numbering_width_follows_total() {
        assert_eq!(number(1, 100), "001");
        assert_eq!(number(100, 100), "100");
    }

    #[test]
    fn single_output_still_creates_folder() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.txt");

        let converted = convert_to_folder(&workspace, id, 1, &Control::silent()).unwrap();

        assert_eq!(converted.folder.unwrap().display(), "Trabalho");
        assert_eq!(converted.document.path.display(), "Trabalho/Arq-01.txt");
        assert_eq!(names_in(&workspace, "Trabalho"), ["Arq-01.txt"]);
    }

    #[test]
    fn every_file_records_converted_to_from_original() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.txt");

        convert_to_folder(&workspace, id, 3, &Control::silent()).unwrap();

        let sources: Vec<_> = (1..=3)
            .map(|n| {
                let path = RelativePath::from_bytes(format!("Trabalho/Arq-0{n}.txt")).unwrap();
                let file = workspace.index_file(&path).unwrap().unwrap();
                workspace
                    .converted_from(file.id)
                    .unwrap()
                    .unwrap()
                    .document
                    .id
            })
            .collect();
        assert_eq!(sources, [id; 3]);
    }

    #[test]
    fn failure_midway_leaves_no_folder_in_workspace() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.txt");
        let (original, _, _) = workspace.open_valid(id).unwrap();

        let result = workspace.publish_folder_of(&original, &Control::silent(), |writer| {
            writer.add(OsStr::new("01.txt"), b"a")?;
            Err(WriteFailure::Writer("boom".to_string()))
        });

        assert!(matches!(result, Err(Error::WriteFailed(_))));
        assert!(!workspace.root().join("Trabalho").exists());
        assert!(is_empty(workspace.tmp_dir()));
    }

    #[test]
    fn cancel_midway_leaves_no_folder_in_workspace() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.txt");
        let (original, _, _) = workspace.open_valid(id).unwrap();
        let control = Control::silent();

        let result = workspace.publish_folder_of(&original, &control, |writer| {
            writer.add(OsStr::new("01.txt"), b"a")?;
            control.cancel();
            writer.add(OsStr::new("02.txt"), b"b")
        });

        assert!(matches!(result, Err(Error::ConversionCancelled(_))));
        assert!(!workspace.root().join("Trabalho").exists());
        assert!(is_empty(workspace.tmp_dir()));
    }
}
