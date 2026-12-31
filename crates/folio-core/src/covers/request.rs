//! A cover asked for: all it takes to answer, without the workspace.

use std::collections::HashSet;
use std::path::PathBuf;

use uuid::Uuid;

use super::maker::Job;
use super::shelf::{Key, Shelf};
use super::{CoverMaker, can_have_cover};
use crate::Result;
use crate::db::columns::uuid_column;
use crate::documents::Document;
use crate::workspace::Workspace;

/// The cover of one document, still to be answered.
pub struct CoverRequest {
    doc: Document,
    root: PathBuf,
    path: PathBuf,
    covers: PathBuf,
    tmp: PathBuf,
}

impl Workspace {
    /// What answering the cover of `id` takes. It does not wait for a batch of
    /// the index, and what it returns does not keep the workspace open.
    pub fn cover_request(&self, id: Uuid) -> Result<CoverRequest> {
        let doc = self.shown_document(id)?;
        Ok(CoverRequest {
            path: doc.path.resolve(self.root()),
            doc,
            root: self.root().to_path_buf(),
            covers: self.covers.clone(),
            tmp: self.tmp_dir().to_path_buf(),
        })
    }

    /// Removes the covers of the documents no longer in the index; an absent
    /// one is still in it. A failure is only logged.
    pub(crate) fn remove_stale_covers(&self) {
        let shelf = Shelf::new(self.covers.clone(), self.tmp_dir().to_path_buf());
        if let Err(error) = shelf.sweep(|| self.indexed_ids()) {
            log::warn!("cannot remove the old covers: {error}");
        }
    }

    fn indexed_ids(&self) -> Result<HashSet<Uuid>> {
        let conn = self.conn();
        let ids = || -> rusqlite::Result<HashSet<Uuid>> {
            conn.prepare("SELECT id FROM documents")?
                .query_map([], |row| uuid_column(row, 0))?
                .collect()
        };
        ids().map_err(|e| self.db_error(e))
    }
}

impl CoverRequest {
    /// The JPEG of the cover, from the cache or drawn now, which may take up
    /// to 20 seconds after its turn; `None` when the document has none, or
    /// none could be made.
    pub fn cover(self) -> Option<Vec<u8>> {
        self.cover_by(CoverMaker::of_the_app())
    }

    /// The cover, made by `maker` when the cache does not have it; `None` when
    /// the document has none, or none could be made now.
    pub(super) fn cover_by(self, maker: &CoverMaker) -> Option<Vec<u8>> {
        if !can_have_cover(&self.doc) {
            return None;
        }
        let key = Key::of(&self.doc);
        // The index catches up, and the screen asks again.
        if !key.is_on_disk(&self.root, &self.path) {
            return None;
        }
        let shelf = Shelf::new(self.covers, self.tmp);
        if let Some(cover) = shelf.read(&key) {
            return cover;
        }
        maker.make(Job {
            doc: self.doc,
            root: self.root,
            path: self.path,
            key,
            shelf,
        })
    }
}
