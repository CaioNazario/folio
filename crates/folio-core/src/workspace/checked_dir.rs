//! Where the UI may send a write: only a directory that really is inside the
//! workspace (spec 01, guarantee 8).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::Workspace;
use super::validate::FOLIO_DIR;
use crate::paths::RelativePath;
use crate::{Error, Result};

impl Workspace {
    /// The directory `dest` (the root for `None`), as a path under the root,
    /// after checking that following every symlink still lands inside the
    /// root and not into `.folio/`. Fails with `OutsideWorkspace` otherwise, before anything is
    /// written.
    pub(crate) fn checked_dir(&self, dest: Option<&RelativePath>) -> Result<PathBuf> {
        let dir = dest.map_or_else(|| self.root().to_path_buf(), |p| p.resolve(self.root()));
        let (real, root) = canonical_pair(self.root(), &dir).map_err(|e| Error::io(&dir, e))?;
        // `.folio/` is Folio's own state, never a destination for the user's files.
        if !real.starts_with(&root) || real.starts_with(root.join(FOLIO_DIR)) {
            return Err(Error::OutsideWorkspace);
        }
        if !real.is_dir() {
            return Err(Error::io(&dir, std::io::ErrorKind::NotADirectory));
        }
        Ok(dir)
    }
}

/// The canonical forms of `path` and of `root`.
fn canonical_pair(root: &Path, path: &Path) -> io::Result<(PathBuf, PathBuf)> {
    Ok((fs::canonicalize(path)?, fs::canonicalize(root)?))
}

/// Whether `path`, after following every symlink, is inside `root`. A path
/// that cannot be resolved (a broken symlink) counts as outside.
pub(crate) fn resolves_inside(root: &Path, path: &Path) -> bool {
    canonical_pair(root, path).is_ok_and(|(real, root)| real.starts_with(root))
}
