//! The covers already made, in `.folio/covers/`, named after the document
//! and the size and time of its file, so a changed file is made again.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;
use uuid::Uuid;

use crate::documents::file_facts::FileFacts;
use crate::workspace::create_dir_if_missing;

/// Where the cover of one version of a document is kept.
pub(super) struct Entry {
    dir: PathBuf,
    id: Uuid,
    path: PathBuf,
}

impl Entry {
    /// `tmp_dir` is inside the state directory, where `covers/` lives too.
    pub(super) fn new(tmp_dir: &Path, id: Uuid, facts: &FileFacts) -> Self {
        let dir = tmp_dir.with_file_name("covers");
        let path = dir.join(format!("{id}-{}-{}.jpg", facts.size, facts.modified_at));
        Self { dir, id, path }
    }

    pub(super) fn load(&self) -> Option<Vec<u8>> {
        // A symlinked `covers/` is not ours to read from.
        let dir = fs::symlink_metadata(&self.dir).ok()?;
        dir.is_dir().then(|| fs::read(&self.path).ok()).flatten()
    }

    /// Writes `cover` atomically and drops the older ones of the document. A
    /// failure is only logged: the cover is still given.
    pub(super) fn store(&self, tmp_dir: &Path, cover: &[u8]) {
        if let Err(error) = self.write(tmp_dir, cover) {
            log::warn!("cannot cache the cover of {}: {error}", self.id);
        }
    }

    fn write(&self, tmp_dir: &Path, cover: &[u8]) -> io::Result<()> {
        create_dir_if_missing(&self.dir).map_err(io::Error::other)?;
        let mut temp = NamedTempFile::new_in(tmp_dir)?;
        temp.write_all(cover)?;
        temp.as_file().sync_all()?;
        temp.persist(&self.path).map_err(|e| e.error)?;
        self.remove_older()
    }

    fn remove_older(&self) -> io::Result<()> {
        let prefix = format!("{}-", self.id);
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if name.starts_with(&prefix) && path != self.path {
                fs::remove_file(&path)?;
            }
        }
        Ok(())
    }
}
