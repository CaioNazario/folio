//! New files are born in a temp file and published without overwriting
//! (guarantee 2).

use std::ffi::OsStr;
use std::fs::File;
use std::fs::Permissions;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use tempfile::{Builder, NamedTempFile, TempDir};

use super::move_with_suffix::place_with_suffix;
use super::rename_no_replace;
use crate::{Error, Result};

/// Writes a new file through a temp in `tmp_dir`, then publishes it as
/// `dest_dir/name`, adding ` (n)` on collision. Returns the final path.
///
/// Any error before publishing drops the temp file, so `dest_dir` never
/// receives a partial file.
pub fn publish_new_file(
    tmp_dir: &Path,
    dest_dir: &Path,
    name: &OsStr,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<PathBuf> {
    // Created `0o666`, so the umask decides (as for any file the user makes):
    // tempfile's own `0600` would break shared folders and other accounts.
    let temp = Builder::new()
        .permissions(Permissions::from_mode(0o666))
        .tempfile_in(tmp_dir)
        .map_err(|e| Error::io(tmp_dir, e))?;
    let temp = fill_temp(temp, write)?;
    match publish_temp(&temp, dest_dir, name) {
        Err(error) if error.crosses_devices() => publish_copy(temp.path(), dest_dir, name),
        published => keep(temp, published?),
    }
}

/// Copies `source` into a hidden `.folio-tmp-*` file inside `dest_dir`, then
/// publishes it there as `name` (with suffix on collision).
///
/// Used when the destination is on another filesystem, where renaming from
/// `.folio/tmp/` fails with `EXDEV`.
pub(crate) fn publish_copy(source: &Path, dest_dir: &Path, name: &OsStr) -> Result<PathBuf> {
    let temp = copy_to_hidden_temp(source, dest_dir)?;
    publish_and_keep(temp, dest_dir, name)
}

/// Copies `source` into a synced hidden temp file inside `dest_dir`.
pub(crate) fn copy_to_hidden_temp(source: &Path, dest_dir: &Path) -> Result<NamedTempFile> {
    let temp = Builder::new()
        .prefix(HIDDEN_TEMP_PREFIX)
        .rand_bytes(HIDDEN_TEMP_RANDOM_LEN)
        .tempfile_in(dest_dir)
        .map_err(|e| Error::io(dest_dir, e))?;
    let temp = fill_temp(temp, |file| {
        io::copy(&mut File::open(source)?, file).map(drop)
    })?;
    keep_source_facts(source, &temp)?;
    Ok(temp)
}

/// An empty hidden `.folio-tmp-*` directory inside `dest_dir`, where a folder
/// can be built on the destination's own filesystem. Created `0o777`, so the
/// umask decides, as for any folder the user makes.
pub(crate) fn hidden_temp_dir(dest_dir: &Path) -> Result<TempDir> {
    Builder::new()
        .prefix(HIDDEN_TEMP_PREFIX)
        .rand_bytes(HIDDEN_TEMP_RANDOM_LEN)
        .permissions(Permissions::from_mode(0o777))
        .tempdir_in(dest_dir)
        .map_err(|e| Error::io(dest_dir, e))
}

/// Gives the copy the mode and the modification time of its source, as
/// `cp -p` does: a file moved by copy must not change on the way.
fn keep_source_facts(source: &Path, temp: &NamedTempFile) -> Result<()> {
    let facts = std::fs::metadata(source).map_err(|e| Error::io(source, e))?;
    let io_error = |e| Error::io(temp.path(), e);
    let file = temp.as_file();
    file.set_permissions(facts.permissions())
        .map_err(io_error)?;
    let modified = facts.modified().map_err(|e| Error::io(source, e))?;
    file.set_modified(modified).map_err(io_error)
}

/// Publishes `temp` as `dest_dir/name` (with suffix on collision).
pub(crate) fn publish_and_keep(
    temp: NamedTempFile,
    dest_dir: &Path,
    name: &OsStr,
) -> Result<PathBuf> {
    let published = publish_temp(&temp, dest_dir, name)?;
    keep(temp, published)
}

/// Prefix of the temp files Folio creates outside `.folio/`; the scan
/// removes leftovers (spec 05).
pub const HIDDEN_TEMP_PREFIX: &str = ".folio-tmp-";

/// Length of the random part of those names.
const HIDDEN_TEMP_RANDOM_LEN: usize = 6;

/// Whether `name` is exactly what [`copy_to_hidden_temp`] generates: the
/// prefix and a random alphanumeric part. A user file that merely starts with
/// the prefix is not one of Folio's leftovers, and must never be deleted.
pub fn is_hidden_temp_name(name: &[u8]) -> bool {
    let Some(random) = name.strip_prefix(HIDDEN_TEMP_PREFIX.as_bytes()) else {
        return false;
    };
    random.len() == HIDDEN_TEMP_RANDOM_LEN && random.iter().all(u8::is_ascii_alphanumeric)
}

fn fill_temp(
    mut temp: NamedTempFile,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<NamedTempFile> {
    write(temp.as_file_mut()).map_err(|e| Error::io(temp.path(), e))?;
    temp.as_file()
        .sync_all()
        .map_err(|e| Error::io(temp.path(), e))?;
    Ok(temp)
}

fn publish_temp(temp: &NamedTempFile, dest_dir: &Path, name: &OsStr) -> Result<PathBuf> {
    place_with_suffix(dest_dir, name, |to| rename_no_replace(temp.path(), to))
}

/// The file now lives at `to`: stop the guard from deleting its old name.
fn keep(temp: NamedTempFile, to: PathBuf) -> Result<PathBuf> {
    temp.into_temp_path()
        .keep()
        .map_err(|e| Error::io(&to, e.error))?;
    Ok(to)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use super::*;
    use crate::integrity::test_support::{mode_the_umask_allows, write_file};

    struct Dirs {
        _root: tempfile::TempDir,
        tmp: PathBuf,
        dest: PathBuf,
    }

    fn dirs() -> Dirs {
        let root = tempfile::tempdir().unwrap();
        let tmp = root.path().join(".folio/tmp");
        let dest = root.path().join("Projeto");
        fs::create_dir_all(&tmp).unwrap();
        fs::create_dir(&dest).unwrap();
        Dirs {
            _root: root,
            tmp,
            dest,
        }
    }

    fn publish(dirs: &Dirs, content: &'static str) -> Result<PathBuf> {
        publish_new_file(&dirs.tmp, &dirs.dest, OsStr::new("Trabalho.md"), |file| {
            file.write_all(content.as_bytes())
        })
    }

    #[test]
    fn publish_writes_content_to_destination() {
        let dirs = dirs();

        let published = publish(&dirs, "# Título").unwrap();

        assert_eq!(published, dirs.dest.join("Trabalho.md"));
        assert_eq!(fs::read_to_string(&published).unwrap(), "# Título");
    }

    #[test]
    fn publish_gives_the_file_the_mode_the_umask_allows() {
        use std::os::unix::fs::PermissionsExt;
        let dirs = dirs();

        let published = publish(&dirs, "conteúdo").unwrap();

        let mode = fs::metadata(published).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, mode_the_umask_allows(&dirs.dest));
    }

    fn is_empty(dir: &Path) -> bool {
        fs::read_dir(dir).unwrap().next().is_none()
    }

    #[test]
    fn publish_leaves_no_temp_file_in_folio_tmp() {
        let dirs = dirs();

        publish(&dirs, "conteúdo").unwrap();

        assert!(is_empty(&dirs.tmp));
    }

    #[test]
    fn publish_adds_suffix_and_keeps_existing_file() {
        let dirs = dirs();
        write_file(&dirs.dest, "Trabalho.md", "antigo");

        let published = publish(&dirs, "novo").unwrap();

        assert_eq!(published, dirs.dest.join("Trabalho (1).md"));
        assert_eq!(fs::read_to_string(&published).unwrap(), "novo");
        let existing = fs::read_to_string(dirs.dest.join("Trabalho.md")).unwrap();
        assert_eq!(existing, "antigo");
    }

    #[test]
    fn publish_discards_temp_file_when_write_fails() {
        let dirs = dirs();

        let result = publish_new_file(&dirs.tmp, &dirs.dest, OsStr::new("Trabalho.md"), |_| {
            Err(io::Error::other("escritor falhou"))
        });

        assert!(matches!(result, Err(Error::Io { .. })));
        assert!(is_empty(&dirs.tmp));
        assert!(is_empty(&dirs.dest));
    }

    #[test]
    fn publish_via_destination_dir_leaves_no_hidden_temp_file() {
        let dirs = dirs();
        let source = write_file(&dirs.tmp, "gerado", "conteúdo");

        let published = publish_copy(&source, &dirs.dest, OsStr::new("Trabalho.md")).unwrap();

        assert_eq!(fs::read_to_string(&published).unwrap(), "conteúdo");
        let names: Vec<_> = fs::read_dir(&dirs.dest)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["Trabalho.md"]);
    }
}
