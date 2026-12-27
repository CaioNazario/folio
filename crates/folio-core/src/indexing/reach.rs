//! What the disk says about one indexed document, outside the listing of its
//! directory.

use std::fs;
use std::io;
use std::iter::successors;

use super::disk::is_document_file;
use crate::error::says_gone;
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::workspace::listing::is_walked_folder;
use crate::workspace::validate::FOLIO_DIR;
use crate::{Error, Result};

/// Whether `found`, a read of the metadata of an indexed path, says nothing
/// is there anymore. Any other failure (a folder the user cannot read, a disk
/// or network error) tells nothing.
pub(super) fn has_left(found: &io::Result<fs::Metadata>) -> bool {
    found.as_ref().is_err_and(says_gone)
}

impl Workspace {
    /// Fails when the root is not there to be listed, or no longer has the
    /// `.folio` it was opened with: an unmounted disk may leave an empty
    /// directory behind. What looks gone while the workspace itself is away is
    /// not known to be.
    pub(super) fn ensure_root(&self) -> Result<()> {
        let proof = match self.state_in_root {
            true => self.root().join(FOLIO_DIR),
            false => self.root().to_path_buf(),
        };
        fs::read_dir(&proof).map_err(|e| Error::io(&proof, e))?;
        Ok(())
    }

    /// Whether the folder itself refuses to be listed, or to let what is in
    /// it be reached. One file that refuses to be read says nothing about it.
    pub(super) fn is_unreadable(&self, dir: &RelativePath) -> bool {
        let full = dir.resolve(self.root());
        let listed = fs::read_dir(&full).and_then(|_| fs::metadata(full.join(".")));
        listed.is_err_and(|e| e.kind() == io::ErrorKind::PermissionDenied)
    }

    /// Whether a scan starting now would find the document at `path`.
    pub(super) fn scan_would_find(&self, path: &RelativePath) -> bool {
        let full = path.resolve(self.root());
        let found = match fs::symlink_metadata(&full) {
            // Nobody knows if it left.
            Err(e) if !says_gone(&e) => return true,
            found => found,
        };
        found.is_ok_and(|found| is_document_file(self.root(), &full, found.file_type()))
            && successors(path.parent(), RelativePath::parent)
                .all(|dir| is_walked_folder(self.root(), &dir))
    }
}

#[cfg(test)]
mod tests {
    use std::io::ErrorKind;

    use super::*;

    #[test]
    fn a_disk_error_does_not_prove_a_path_is_gone() {
        let kinds = [
            ErrorKind::NotFound,
            ErrorKind::NotADirectory,
            ErrorKind::PermissionDenied,
            ErrorKind::NotConnected,
            ErrorKind::TimedOut,
            ErrorKind::NetworkUnreachable,
            ErrorKind::Other,
        ];

        let proven = kinds.map(|kind| has_left(&Err(kind.into())));

        assert_eq!(proven, [true, true, false, false, false, false, false]);
    }
}
