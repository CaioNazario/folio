//! What the disk has directly in a directory (spec 05, step 1).

use std::fs;
use std::path::Path;

use crate::error::says_gone;
use crate::paths::RelativePath;
use crate::workspace::checked_dir::resolves_inside;
use crate::workspace::ops::entry_path;
use crate::{Error, Result};

/// Paths of the entries directly in `dir` that are not directories: regular
/// files and symlinks to files inside the workspace (symlinks to directories
/// are never followed).
/// None when `dir` is gone from disk.
pub fn file_paths(root: &Path, dir: Option<&RelativePath>) -> Result<Vec<RelativePath>> {
    let full = dir.map_or_else(|| root.to_path_buf(), |dir| dir.resolve(root));
    let entries = match fs::read_dir(&full) {
        Ok(entries) => entries,
        // A directory gone from disk has nothing: its documents become missing.
        Err(e) if says_gone(&e) => return Ok(Vec::new()),
        Err(e) => return Err(Error::io(&full, e)),
    };
    ensure_can_enter(&full)?;
    #[cfg(test)]
    let entries = broken_listing::apply(&full, entries);
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| Error::io(&full, e))?;
        if is_document_entry(root, &full, &entry)? {
            paths.push(entry_path(dir, &entry.file_name())?);
        }
    }
    Ok(paths)
}

/// A folder may list its names and let none of them be reached (mode 0644):
/// that is the folder failing, not each of its files.
fn ensure_can_enter(folder: &Path) -> Result<()> {
    match fs::symlink_metadata(folder.join(".")) {
        Err(e) if !says_gone(&e) => Err(Error::io(folder, e)),
        _ => Ok(()),
    }
}

/// The rule of [`is_document_file`] for an entry of the listing.
fn is_document_entry(root: &Path, folder: &Path, entry: &fs::DirEntry) -> Result<bool> {
    let path = entry.path();
    // Part of the listing: what fails here says the folder cannot be read.
    let kind = entry.file_type().map_err(|e| Error::io(folder, e))?;
    Ok(is_document_file(root, &path, kind))
}

/// The rule of [`file_paths`] for the file at `path`, of type `kind` there.
/// Only a regular file: opening a pipe or a device may never return. A link
/// counts by what it leads to, and never when it leaves the workspace or is
/// broken: those are never read (spec 04).
pub fn is_document_file(root: &Path, path: &Path, kind: fs::FileType) -> bool {
    if !kind.is_symlink() {
        return kind.is_file();
    }
    resolves_inside(root, path) && fs::metadata(path).is_ok_and(|found| found.is_file())
}

/// Lets a test break the listing of a folder halfway, as a failing disk does,
/// on the thread that runs the scan.
#[cfg(test)]
pub(super) mod broken_listing {
    use std::cell::RefCell;
    use std::fs::DirEntry;
    use std::io;
    use std::iter;
    use std::path::{Path, PathBuf};

    /// `EIO`.
    const DISK_ERROR: i32 = 5;

    thread_local!(static FOLDER: RefCell<Option<PathBuf>> = RefCell::default());

    pub fn set(folder: PathBuf) {
        FOLDER.set(Some(folder));
    }

    /// `entries`, cut after the first one by an error when `folder` is broken.
    pub fn apply<'a>(
        folder: &Path,
        entries: impl Iterator<Item = io::Result<DirEntry>> + 'a,
    ) -> Box<dyn Iterator<Item = io::Result<DirEntry>> + 'a> {
        if FOLDER.with_borrow(|broken| broken.as_deref() != Some(folder)) {
            return Box::new(entries);
        }
        let error = io::Error::from_raw_os_error(DISK_ERROR);
        Box::new(entries.take(1).chain(iter::once(Err(error))))
    }
}
