//! Where the UI may send a write: only a directory that really is inside the
//! workspace (spec 01, guarantee 8).

use std::fs;
use std::path::PathBuf;

use super::Workspace;
use crate::paths::RelativePath;
use crate::{Error, Result};

impl Workspace {
    /// The directory `dest` (the root for `None`), as a path under the root,
    /// after checking that following every symlink still lands inside the
    /// root. Fails with `OutsideWorkspace` otherwise, before anything is
    /// written.
    pub(crate) fn checked_dir(&self, dest: Option<&RelativePath>) -> Result<PathBuf> {
        let dir = dest.map_or_else(|| self.root().to_path_buf(), |p| p.resolve(self.root()));
        let real = fs::canonicalize(&dir).map_err(|e| Error::io(&dir, e))?;
        let root = fs::canonicalize(self.root()).map_err(|e| Error::io(self.root(), e))?;
        if !real.starts_with(root) {
            return Err(Error::OutsideWorkspace);
        }
        if !real.is_dir() {
            return Err(Error::io(&dir, std::io::ErrorKind::NotADirectory));
        }
        Ok(dir)
    }
}
