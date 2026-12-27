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
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| Error::io(&full, e))?;
        if is_document_entry(root, &entry)? {
            paths.push(entry_path(dir, &entry.file_name())?);
        }
    }
    Ok(paths)
}

/// Not a directory, and not a symlink that leaves the workspace (or is
/// broken): those are never read (spec 04).
fn is_document_entry(root: &Path, entry: &fs::DirEntry) -> Result<bool> {
    let path = entry.path();
    let kind = entry.file_type().map_err(|e| Error::io(&path, e))?;
    Ok(is_document_file(root, &path, kind))
}

/// The rule of [`file_paths`] for the file at `path`, of type `kind` there.
pub fn is_document_file(root: &Path, path: &Path, kind: fs::FileType) -> bool {
    !path.is_dir() && (!kind.is_symlink() || resolves_inside(root, path))
}
