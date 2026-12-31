//! Deleting for good from the Folio trash (spec 11, "Restaurar, apagar e
//! esvaziar"): the only place the Folio deletes permanently.

use std::fs;
use std::io;
use std::path::Path;

use rusqlite::Params;
use uuid::Uuid;

use crate::db::rebase::drop_marks;
use crate::workspace::Workspace;
use crate::{Error, Result};

/// How long an item waits in the trash before it is deleted for good.
pub const TRASH_RETENTION_MS: i64 = 30 * 24 * 60 * 60 * 1000;

impl Workspace {
    /// Deletes the items trashed more than [`TRASH_RETENTION_MS`] ago.
    /// Returns how many were deleted.
    pub fn purge_expired_trash(&self) -> Result<u64> {
        let cutoff = self.clock.now_millis() - TRASH_RETENTION_MS;
        let select = "SELECT id FROM trash WHERE deleted_at < ?1";
        self.delete_trashed(select, [cutoff])
    }

    /// The housekeeping on opening: finds the orphans of a lost database,
    /// then deletes what is past the retention. A failure only goes to the log.
    pub(crate) fn tidy_trash(&self) {
        let outcome = self
            .adopt_orphan_trash()
            .and_then(|_| self.purge_expired_trash());
        if let Err(error) = outcome {
            log::warn!("cannot tidy the folio trash: {error}");
        }
    }

    /// Deletes every item in the trash. Returns how many were deleted.
    pub fn empty_trash(&self) -> Result<u64> {
        self.delete_trashed("SELECT id FROM trash", [])
    }

    /// Deletes the items `select` picks, from the disk first and then from
    /// the table (spec 01, guarantee 5).
    fn delete_trashed(&self, select: &str, params: impl Params) -> Result<u64> {
        let ids = self.trashed_ids(select, params)?;
        for id in &ids {
            self.delete_item(id)?;
        }
        Ok(ids.len() as u64)
    }

    fn trashed_ids(&self, select: &str, params: impl Params) -> Result<Vec<String>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(select).map_err(|e| self.db_error(e))?;
        let ids = stmt.query_map(params, |row| row.get(0));
        ids.and_then(Iterator::collect)
            .map_err(|e| self.db_error(e))
    }

    fn delete_item(&self, id: &str) -> Result<()> {
        // Only a canonical uuid names a folder of the trash: any other id is a
        // damaged row, and it must not steer a deletion out of the trash.
        let canonical = Uuid::parse_str(id).is_ok_and(|uuid| uuid.to_string() == id);
        if canonical {
            remove_entry(&self.trash_dir().join(id))?;
        }
        let mut conn = self.conn();
        let deleted = conn.transaction().and_then(|tx| {
            if canonical {
                drop_marks(&tx, id)?;
            }
            tx.execute("DELETE FROM trash WHERE id = ?1", [id])?;
            tx.commit()
        });
        deleted.map_err(|e| self.db_error(e))
    }
}

/// Removes the folder of a trashed item. A link or a stray file in its
/// place is removed itself, never what it points to.
fn remove_entry(dir: &Path) -> Result<()> {
    let removed = match fs::symlink_metadata(dir) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => Err(error),
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(dir),
        Ok(_) => fs::remove_file(dir),
    };
    removed.map_err(|e| Error::io(dir, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folio_trash::test_support::indexed;
    use crate::workspace::test_env::TestEnv;

    const DAY: i64 = 24 * 60 * 60 * 1000;

    /// Trashes `path` when the clock reads `at`.
    fn trashed_at(env: &TestEnv, workspace: &Workspace, path: &str, at: i64) {
        let doc = indexed(workspace, path);
        env.clock.set(at);
        workspace.trash_document(doc).unwrap();
    }

    fn names(workspace: &Workspace) -> Vec<String> {
        let items = workspace.list_trash().unwrap();
        items.into_iter().map(|item| item.name).collect()
    }

    #[test]
    fn purge_deletes_items_older_than_30_days() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        trashed_at(&env, &workspace, "Velho.pdf", 1_000);
        env.clock.set(1_000 + 30 * DAY + 1);

        let purged = workspace.purge_expired_trash().unwrap();

        assert_eq!((purged, names(&workspace)), (1, Vec::<String>::new()));
        let left = std::fs::read_dir(workspace.root().join(".folio/trash")).unwrap();
        assert_eq!(left.count(), 0);
    }

    #[test]
    fn purge_keeps_items_newer_than_30_days() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        trashed_at(&env, &workspace, "Velho.pdf", 1_000);
        trashed_at(&env, &workspace, "Novo.pdf", 1_000 + 20 * DAY);
        env.clock.set(1_000 + 31 * DAY);

        let purged = workspace.purge_expired_trash().unwrap();

        assert_eq!(
            (purged, names(&workspace)),
            (1, vec!["Novo.pdf".to_string()])
        );
    }

    #[test]
    fn empty_trash_deletes_everything() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        trashed_at(&env, &workspace, "Um.pdf", 1_000);
        trashed_at(&env, &workspace, "Dois.pdf", 2_000);

        let emptied = workspace.empty_trash().unwrap();

        assert_eq!((emptied, names(&workspace)), (2, Vec::<String>::new()));
    }

    #[test]
    fn purge_removes_a_symlinked_item_folder_without_touching_its_target() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        trashed_at(&env, &workspace, "Velho.pdf", 1_000);
        let item = std::fs::read_dir(workspace.root().join(".folio/trash")).unwrap();
        let folder = item.into_iter().next().unwrap().unwrap().path();
        let elsewhere = env.dir("Fora");
        std::fs::write(elsewhere.join("precioso.txt"), "meu").unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &folder).unwrap();

        workspace.empty_trash().unwrap();

        assert!(elsewhere.join("precioso.txt").is_file());
        assert!(std::fs::symlink_metadata(&folder).is_err());
    }

    #[test]
    fn purge_never_touches_the_disk_for_a_row_whose_id_is_not_a_uuid() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let outside = workspace.root().join(".folio/Fora");
        std::fs::create_dir_all(&outside).unwrap();
        // The trash folder exists, so `trash/../Fora` would resolve.
        std::fs::create_dir_all(workspace.root().join(".folio/trash")).unwrap();
        std::fs::write(outside.join("precioso.txt"), "meu").unwrap();
        let sql =
            "INSERT INTO trash VALUES ('../Fora', NULL, 'dir', 'workspace', CAST('x' AS BLOB), 0)";
        workspace.conn().execute(sql, []).unwrap();

        workspace.empty_trash().unwrap();

        assert!(outside.join("precioso.txt").is_file());
        assert!(workspace.list_trash().unwrap().is_empty());
    }

    #[test]
    fn opening_the_workspace_purges_expired_trash() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        trashed_at(&env, &workspace, "Velho.pdf", 1_000);
        drop(workspace);
        env.clock.set(1_000 + 31 * DAY);

        let workspace = env.open_workspace();

        assert!(names(&workspace).is_empty());
    }
}
