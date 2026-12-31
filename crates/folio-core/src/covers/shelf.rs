//! The `covers/` folder of a workspace (spec 17, "Cache").
//!
//! A cover file is the JPEG followed by its BLAKE3. It is published whole, and
//! one whose hash does not match is not a cover: a file cut short or altered
//! is made again instead of reaching the screen.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use rustix::fs::OFlags;
use uuid::Uuid;

use crate::documents::Document;
use crate::documents::file_facts::FileFacts;
use crate::indexing::is_document_file;
use crate::integrity::publish_new_file;
use crate::size_limit::read_capped;
use crate::workspace::{create_dir_if_missing, refuse_symlink};
use crate::{Error, Result};

/// More than any cover takes: a bigger file in the folder is not one.
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;

/// How many interrupted drawings leave a document without cover.
const ATTEMPTS: u32 = 2;

/// The version of a document a cover is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Key {
    id: Uuid,
    size: u64,
    modified_at: i64,
}

impl Key {
    /// The version of `doc` the index knows.
    pub(super) fn of(doc: &Document) -> Self {
        Self {
            id: doc.id,
            size: doc.size,
            modified_at: doc.modified_at,
        }
    }

    /// Whether the file at `path`, of the workspace at `root`, is this version
    /// and may be read, by the rule of the listing: a regular file, or a link
    /// to one that does not leave the workspace. The one place a cover is ever
    /// drawn or kept from.
    pub(super) fn is_on_disk(&self, root: &Path, path: &Path) -> bool {
        let entry = fs::symlink_metadata(path);
        let readable = entry.is_ok_and(|e| is_document_file(root, path, e.file_type()));
        let same =
            |facts: FileFacts| (facts.size, facts.modified_at) == (self.size, self.modified_at);
        readable && FileFacts::read(path).is_ok_and(same)
    }

    fn file_name(&self, kind: &str) -> String {
        format!("{}-{}-{}.{kind}", self.id, self.size, self.modified_at)
    }

    /// The empty file that says the drawing number `attempt` began.
    fn mark_name(&self, attempt: u32) -> String {
        self.file_name(&format!("try{attempt}"))
    }
}

/// The covers kept on disk. New files are born in `tmp`.
#[derive(Clone)]
pub(super) struct Shelf {
    dir: PathBuf,
    tmp: PathBuf,
}

impl Shelf {
    pub(super) fn new(dir: PathBuf, tmp: PathBuf) -> Self {
        Self { dir, tmp }
    }

    /// The folder, unless a link took its place: nothing is read, written or
    /// removed through one (as with `trash/`, spec 03). Writing refuses it in
    /// [`create_dir_if_missing`].
    fn folder(&self) -> Option<&Path> {
        refuse_symlink(&self.dir).ok()?;
        Some(&self.dir)
    }

    /// What is kept for `key`: its cover, or that it has none; `None` when
    /// the folder says nothing about it.
    pub(super) fn read(&self, key: &Key) -> Option<Option<Vec<u8>>> {
        let file = read_file(&self.folder()?.join(key.file_name("cover")))?;
        if file.is_empty() {
            return Some(None);
        }
        unsealed(file).map(Some)
    }

    /// Keeps `cover` for `key`, "no cover" as an empty file. A failure is only
    /// logged: the cover is answered all the same.
    pub(super) fn keep(&self, key: &Key, cover: Option<&[u8]>) {
        let name = key.file_name("cover");
        self.remove_others(key.id, &name);
        let content = cover.map(sealed).unwrap_or_default();
        if let Err(error) = self.publish(&name, &content) {
            log::warn!("cannot keep the cover of {}: {error}", key.id);
        }
    }

    /// Whether drawing `key` was interrupted too often to be tried again.
    pub(super) fn gave_up(&self, key: &Key) -> bool {
        self.attempts(key) >= ATTEMPTS
    }

    /// How many drawings of `key` began and never ended.
    fn attempts(&self, key: &Key) -> u32 {
        let Some(dir) = self.folder() else {
            return 0;
        };
        // Whatever has the name of a mark counts, or one planted where the
        // next goes would keep the drawing unmarked. No link is followed.
        let marked = |attempt: &u32| {
            let path = dir.join(key.mark_name(*attempt));
            fs::symlink_metadata(path).is_ok()
        };
        (1..=ATTEMPTS).rev().find(marked).unwrap_or(0)
    }

    /// Leaves on disk that a drawing of `key` begins, and tells where. Without the mark, as
    /// on a full disk, the cover is drawn all the same.
    pub(super) fn mark(&self, key: &Key) -> Option<PathBuf> {
        let path = self.dir.join(key.mark_name(self.attempts(key) + 1));
        let marked = create_dir_if_missing(&self.dir)
            .and_then(|()| File::create_new(&path).map_err(|e| Error::io(&path, e)));
        if let Err(error) = marked {
            log::warn!("cannot mark the cover of {}: {error}", key.id);
            return None;
        }
        Some(path)
    }

    /// Takes out the one mark at `path`, unless a link took the folder's place.
    pub(super) fn remove_mark(&self, path: PathBuf) {
        if self.folder().is_some() {
            self.remove(vec![path]);
        }
    }

    /// Takes the marks of `key` out: a drawing of it ended.
    pub(super) fn unmark(&self, key: &Key) {
        let Some(dir) = self.folder() else {
            return;
        };
        let marks = (1..=ATTEMPTS).map(|n| dir.join(key.mark_name(n)));
        self.remove(marks.collect());
    }

    /// Removes what the folder has of `id` besides `name`: its older versions.
    fn remove_others(&self, id: Uuid, name: &str) {
        self.remove(self.files(|file, of| of == Some(id) && file != name));
    }

    /// Removes the covers of the documents `indexed` does not have. It is
    /// asked after the folder is listed, so a cover made meanwhile stays.
    pub(super) fn sweep(&self, indexed: impl FnOnce() -> Result<HashSet<Uuid>>) -> Result<()> {
        let covers = self.files(|_, of| of.is_some());
        if covers.is_empty() {
            return Ok(());
        }
        let indexed = indexed()?;
        let kept = |path: &PathBuf| id_of(path).is_some_and(|id| indexed.contains(&id));
        self.remove(covers.into_iter().filter(|path| !kept(path)).collect());
        Ok(())
    }

    /// The files of the folder `wanted` picks by their name and by the
    /// document it names, if it is the name of a cover or of a mark.
    fn files(&self, wanted: impl Fn(&str, Option<Uuid>) -> bool) -> Vec<PathBuf> {
        let entries = self.folder().and_then(|dir| fs::read_dir(dir).ok());
        let entries = entries.into_iter().flatten().flatten();
        let picked = |path: &PathBuf| {
            let name = path.file_name().and_then(OsStr::to_str);
            name.is_some_and(|name| wanted(name, id_of(path)))
        };
        entries.map(|entry| entry.path()).filter(picked).collect()
    }

    fn remove(&self, files: Vec<PathBuf>) {
        for path in files.into_iter().filter(|path| !is_planted(path)) {
            if let Err(error) = remove_if_there(&path) {
                log::warn!("cannot remove an old cover: {error}");
            }
        }
    }

    fn publish(&self, name: &str, content: &[u8]) -> Result<()> {
        create_dir_if_missing(&self.dir)?;
        let path = self.dir.join(name);
        if is_planted(&path) {
            return Ok(());
        }
        remove_if_there(&path)?;
        let write = |file: &mut File| file.write_all(content);
        publish_new_file(&self.tmp, &self.dir, OsStr::new(name), write).map(drop)
    }
}

/// The document of a file named as a cover or a mark is:
/// `<id>-<size>-<modified_at>.<cover|tryN>`.
fn id_of(path: &Path) -> Option<Uuid> {
    let (stem, kind) = path.file_name()?.to_str()?.rsplit_once('.')?;
    let (id, version) = stem.split_at_checked(uuid::fmt::Hyphenated::LENGTH)?;
    let (size, modified_at) = version.strip_prefix('-')?.split_once('-')?;
    let known = kind == "cover" || (1..=ATTEMPTS).any(|n| kind == format!("try{n}"));
    let versioned = size.parse::<u64>().is_ok() && modified_at.parse::<i64>().is_ok();
    (known && versioned).then(|| Uuid::try_parse(id).ok())?
}

/// The bytes of a regular file. The folder may come from someone else: a link
/// is not followed, and a pipe does not hold the one who opens it.
fn read_file(path: &Path) -> Option<Vec<u8>> {
    let flags = OFlags::NOFOLLOW | OFlags::NONBLOCK;
    let mut options = File::options();
    options.read(true).custom_flags(flags.bits() as i32);
    let file = options.open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    read_capped(file, path, MAX_FILE_BYTES).ok()
}

/// Whether something that is not a regular file has the name at `path`: not
/// Folio's to read, write over or remove.
fn is_planted(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|found| !found.is_file())
}

fn remove_if_there(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Error::io(path, e)),
        _ => Ok(()),
    }
}

fn sealed(cover: &[u8]) -> Vec<u8> {
    [cover, blake3::hash(cover).as_bytes()].concat()
}

/// The cover in `file`, when its hash is the one of what comes before it.
fn unsealed(mut file: Vec<u8>) -> Option<Vec<u8>> {
    let end = file.len().checked_sub(blake3::OUT_LEN)?;
    let hash = file.split_off(end);
    (blake3::hash(&file).as_bytes() == hash.as_slice()).then_some(file)
}
