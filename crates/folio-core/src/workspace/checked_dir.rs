//! Where the UI may send a write: only a directory that really is inside the
//! workspace (spec 01, guarantee 8).

use std::fs;
use std::path::PathBuf;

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
        let real = fs::canonicalize(&dir).map_err(|e| Error::io(&dir, e))?;
        let root = fs::canonicalize(self.root()).map_err(|e| Error::io(self.root(), e))?;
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
