//! The end of a full scan: what no reconciliation reached (spec 05).

use std::collections::HashSet;
use std::fs;

use super::reach::has_left;
use crate::Result;
use crate::db::rebase::{PathTable, delete_path, is_set_aside, table_paths};
use crate::documents::index::mark_missing;
use crate::paths::RelativePath;
use crate::workspace::Workspace;

impl Workspace {
    /// Documents inside `top` (the whole workspace for `None`) whose
    /// directory was not walked (deleted, renamed or now hidden) are missing
    /// too: no reconciliation reached them. The disk has the last word, since a
    /// folder may have arrived after its parent was listed.
    pub(crate) fn mark_unvisited_missing(
        &self,
        top: Option<&RelativePath>,
        visited: &HashSet<Option<RelativePath>>,
    ) -> Result<u64> {
        let now = self.clock.now_millis();
        // Open from the read to the last mark: no folder moves through Folio in
        // between, and the lists on the screen go on being read.
        let batch = self.begin_batch()?;
        let mut gone = self.documents_inside(top)?;
        gone.retain(|doc| {
            !visited.contains(&doc.path.parent()) && !self.scan_would_find(&doc.path)
        });
        #[cfg(test)]
        before_writes::run();
        // A root that left during the checks above proves nothing.
        self.ensure_root()?;
        let mut conn = self.conn();
        for doc in &gone {
            mark_missing(&mut conn, doc.id, now).map_err(|e| self.db_error(e))?;
        }
        drop(conn);
        batch.commit()?;
        Ok(gone.len() as u64)
    }

    /// Icons and favorites tied to a directory that no longer exists (renamed
    /// or deleted outside Folio) are dropped (specs 03, 05 and 06).
    pub(super) fn remove_orphan_dirs(&self) -> Result<()> {
        let batch = self.begin_batch()?;
        for table in [PathTable::Icons, PathTable::Favorites] {
            self.remove_orphans_in(table)?;
        }
        batch.commit()
    }

    fn remove_orphans_in(&self, table: PathTable) -> Result<()> {
        // The connection is not held while the disk is looked at.
        let mut orphans = table_paths(&self.conn(), table).map_err(|e| self.db_error(e))?;
        // The set aside ones go with their trash item, not by looking at the disk.
        orphans.retain(|path| !is_set_aside(path) && self.is_orphan_dir(path));
        #[cfg(test)]
        before_writes::run();
        self.ensure_root()?;
        let conn = self.conn();
        for path in &orphans {
            delete_path(&conn, table, path).map_err(|e| self.db_error(e))?;
        }
        Ok(())
    }

    /// Whether no directory is at `path` anymore, as far as the user can see.
    fn is_orphan_dir(&self, path: &RelativePath) -> bool {
        let found = fs::metadata(path.resolve(self.root()));
        has_left(&found) || found.is_ok_and(|found| !found.is_dir())
    }
}

/// Lets a test act between the look at the disk and the writes it leads to.
#[cfg(test)]
pub(super) mod before_writes {
    use std::cell::RefCell;

    type Action = Box<dyn Fn()>;

    thread_local!(static ACTION: RefCell<Option<Action>> = RefCell::default());

    pub fn set(action: impl Fn() + 'static) {
        ACTION.set(Some(Box::new(action)));
    }

    pub fn run() {
        ACTION.with_borrow(|action| action.iter().for_each(|action| action()));
    }
}
