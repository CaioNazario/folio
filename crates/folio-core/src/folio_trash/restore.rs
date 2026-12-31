//! Restoring an item from the Folio trash (spec 11, "Restaurar").

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Error::QueryReturnedNoRows;
use uuid::Uuid;

use super::{TrashKind, TrashOrigin};
use crate::db::rebase::{bring_back, bring_marks_back};
use crate::inbox::check_plain_file_name;
use crate::indexing::ScanOptions;
use crate::integrity::move_with_suffix;
use crate::paths::{RelativePath, os_bytes};
use crate::workspace::Workspace;
use crate::workspace::connection::ConnectionGuard;
use crate::{Error, Result};

impl Workspace {
    /// Puts the trash item `id` back where it was (spec 11). `inbox` is the
    /// inbox folder, where a file of the inbox goes back to.
    pub fn restore_from_trash(&self, id: Uuid, inbox: Option<&Path>) -> Result<()> {
        let stored = self.stored_item(id)?;
        let (dir, item) = self.entry_on_disk(id, &stored)?;
        let target = self.restore_target(&stored, inbox)?;
        let moved = self.take_out(id, (&dir, &item), &target.dir)?;
        self.reindex_restored(&stored, &target, &moved)
    }

    /// Moves the item out of its folder of the trash into `dest` and drops
    /// its row. Returns where it is now.
    fn take_out(&self, id: Uuid, (dir, item): (&Path, &Path), dest: &Path) -> Result<PathBuf> {
        // Held from before the disk until the index follows, as in `delete_dir`:
        // a purge or a rename in between would decide where the marks go.
        let conn = self.conn();
        let moved = move_with_suffix(item, dest)?;
        remove_item_folder(dir);
        // Outside the workspace (the inbox) there is no folder to give back.
        let top = RelativePath::from_absolute(self.root(), &moved).ok();
        self.forget_trashed(conn, id, top.as_ref())?;
        Ok(moved)
    }

    /// The item's folder in the trash and the item inside it, once both are
    /// known to be what the Folio put there: a plain name in a plain folder.
    fn entry_on_disk(&self, id: Uuid, stored: &Stored) -> Result<(PathBuf, PathBuf)> {
        check_plain_file_name(&stored.name)?;
        let dir = self.trash_dir().join(id.to_string());
        if !fs::symlink_metadata(&dir).is_ok_and(|meta| meta.is_dir()) {
            return Err(Error::TrashItemNotFound(id));
        }
        let item = dir.join(os_bytes::from_bytes(&stored.name));
        Ok((dir, item))
    }

    /// Where the item goes back to: the inbox for a file of the inbox,
    /// otherwise the folder it was in, or the root when that is gone.
    fn restore_target(&self, stored: &Stored, inbox: Option<&Path>) -> Result<Target> {
        if stored.origin == TrashOrigin::Inbox {
            let dir = inbox.ok_or_else(|| Error::InboxNotFound(PathBuf::new()))?;
            return Ok(Target {
                dir: dir.to_path_buf(),
                parent: None,
            });
        }
        let parent = self.usable_parent(stored.original.as_ref());
        Ok(Target {
            dir: self.checked_dir(parent.as_ref())?,
            parent,
        })
    }

    /// The folder the item was in, as long as it is still a real directory
    /// inside the workspace; otherwise the root, as `None`.
    fn usable_parent(&self, original: Option<&RelativePath>) -> Option<RelativePath> {
        let parent = original.and_then(RelativePath::parent)?;
        self.checked_dir(Some(&parent)).ok().map(|_| parent)
    }

    /// Brings the index in step with what came back to the workspace.
    fn reindex_restored(&self, stored: &Stored, target: &Target, moved: &Path) -> Result<()> {
        if stored.origin == TrashOrigin::Inbox {
            return Ok(());
        }
        if stored.kind == TrashKind::Document {
            return self.reconcile_dir(target.parent.as_ref()).map(drop);
        }
        let top = RelativePath::from_absolute(self.root(), moved)?;
        // Before the walk: what it cannot read is back all the same.
        self.bring_back_deleted(stored, &top);
        self.reindex_tree(top)
    }

    /// Lists again, under `top`, what the deletion of the folder marked missing.
    fn bring_back_deleted(&self, stored: &Stored, top: &RelativePath) {
        let Some(original) = &stored.original else {
            return;
        };
        self.update_index_after_disk(|conn| {
            let now = self.clock.now_millis();
            bring_back(conn, original, top, stored.deleted_at, now)
        });
        // The walk finds them unchanged and reads none: some may never have been.
        self.passes.request();
    }

    /// Reconciles `top` and the folders below it that a scan would walk and can
    /// read.
    fn reindex_tree(&self, top: RelativePath) -> Result<()> {
        let (mut pending, mut visited) = (vec![top.clone()], HashSet::new());
        while let Some(dir) = pending.pop() {
            let options = ScanOptions {
                remove_temp_files: false,
            };
            if self.scan_dir(Some(&dir), options)?.is_none() {
                continue;
            }
            // As in the scan: another workspace in there is never entered.
            let folders = self.folders_in(Some(&dir))?.unwrap_or_default();
            pending.extend(folders);
            visited.insert(Some(dir));
        }
        // What had left before the deletion was brought back with the rest.
        self.mark_unvisited_missing(Some(&top), &visited).map(drop)
    }

    /// The row of the trash item `id`.
    fn stored_item(&self, id: Uuid) -> Result<Stored> {
        let sql = "SELECT original_path, kind, origin, name, deleted_at
                   FROM trash WHERE id = ?1";
        let found = self.conn().query_row(sql, [id.to_string()], |row| {
            let (kind, origin): (String, String) = (row.get(1)?, row.get(2)?);
            Ok(Stored {
                original: row.get(0)?,
                kind: TrashKind::from_db(&kind),
                origin: TrashOrigin::from_db(&origin),
                name: row.get(3)?,
                deleted_at: row.get(4)?,
            })
        });
        found.map_err(|error| match error {
            QueryReturnedNoRows => Error::TrashItemNotFound(id),
            other => self.db_error(other),
        })
    }

    /// Drops the row of the item that left the trash for `back_at`. In the
    /// same transaction its marks follow it: a scan never sees them ownerless.
    fn forget_trashed(
        &self,
        mut conn: ConnectionGuard<'_>,
        id: Uuid,
        back_at: Option<&RelativePath>,
    ) -> Result<()> {
        let (id, now) = (id.to_string(), self.clock.now_millis());
        let forgotten = conn.transaction().and_then(|tx| {
            if let Some(top) = back_at {
                bring_marks_back(&tx, &id, top, now)?;
            }
            tx.execute("DELETE FROM trash WHERE id = ?1", [&id])?;
            tx.commit()
        });
        forgotten.map_err(|e| self.db_error(e))
    }
}

/// Removes the folder the restored item left. The item is back by now, so
/// something else in there is no reason to leave the index behind.
fn remove_item_folder(dir: &Path) {
    if let Err(error) = fs::remove_dir(dir) {
        log::warn!("a restored item left {} behind: {error}", dir.display());
    }
}

/// What the restoration needs from a row of the trash.
struct Stored {
    original: Option<RelativePath>,
    kind: TrashKind,
    origin: TrashOrigin,
    name: Vec<u8>,
    deleted_at: i64,
}

/// The folder an item goes back into, and the project or folder it is in the
/// workspace (`None` at the root, and for the inbox).
struct Target {
    dir: PathBuf,
    parent: Option<RelativePath>,
}

#[cfg(test)]
mod tests {
    use std::fs;

    use uuid::Uuid;

    use crate::Error;
    use crate::folio_trash::test_support::indexed;
    use crate::paths::RelativePath;
    use crate::workspace::test_env::TestEnv;
    use crate::workspace::{InvalidName, Workspace};

    fn rel(path: &str) -> RelativePath {
        RelativePath::from_bytes(path).unwrap()
    }

    fn only_item(workspace: &Workspace) -> Uuid {
        let items = workspace.list_trash().unwrap();
        Uuid::parse_str(&items[0].id).unwrap()
    }

    #[test]
    fn restore_puts_document_back_with_same_id() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        workspace.trash_document(doc).unwrap();

        workspace
            .restore_from_trash(only_item(&workspace), None)
            .unwrap();

        let back = workspace.root().join("Faculdade/Trabalho.pdf");
        assert_eq!(fs::read(back).unwrap(), b"%PDF-1.7\n");
        let listed = workspace.list_documents(Some(&rel("Faculdade"))).unwrap();
        assert_eq!(listed[0].id, doc);
    }

    #[test]
    fn restore_adds_suffix_when_name_is_taken() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        workspace.trash_document(doc).unwrap();
        fs::write(workspace.root().join("Faculdade/Trabalho.pdf"), "outro").unwrap();

        workspace
            .restore_from_trash(only_item(&workspace), None)
            .unwrap();

        let kept = workspace.root().join("Faculdade/Trabalho.pdf");
        assert_eq!(fs::read(kept).unwrap(), b"outro");
        let back = workspace.root().join("Faculdade/Trabalho (1).pdf");
        assert_eq!(fs::read(back).unwrap(), b"%PDF-1.7\n");
    }

    #[test]
    fn restore_goes_to_root_when_original_folder_is_gone() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        workspace.trash_document(doc).unwrap();
        fs::remove_dir(workspace.root().join("Faculdade")).unwrap();

        workspace
            .restore_from_trash(only_item(&workspace), None)
            .unwrap();

        let back = workspace.root().join("Trabalho.pdf");
        assert_eq!(fs::read(back).unwrap(), b"%PDF-1.7\n");
    }

    #[test]
    fn restore_dir_brings_back_its_documents() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/TCC/Texto.pdf");
        workspace.delete_dir(&rel("Faculdade")).unwrap();

        workspace
            .restore_from_trash(only_item(&workspace), None)
            .unwrap();

        let listed = workspace
            .list_documents(Some(&rel("Faculdade/TCC")))
            .unwrap();
        assert_eq!(listed[0].id, doc);
    }

    #[test]
    fn restore_returns_inbox_file_to_the_inbox() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Edital.pdf"), "edital").unwrap();
        workspace.trash_inbox_file(&inbox, b"Edital.pdf").unwrap();

        workspace
            .restore_from_trash(only_item(&workspace), Some(&inbox))
            .unwrap();

        assert_eq!(fs::read(inbox.join("Edital.pdf")).unwrap(), b"edital");
        assert!(!workspace.root().join("Edital.pdf").exists());
    }

    #[test]
    fn restore_fails_with_trash_item_not_found_for_an_unknown_id() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let unknown = Uuid::nil();

        let result = workspace.restore_from_trash(unknown, None);

        assert!(matches!(result, Err(Error::TrashItemNotFound(id)) if id == unknown));
    }

    #[test]
    fn trash_entry_with_tampered_name_is_refused() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Trabalho.pdf");
        workspace.trash_document(doc).unwrap();
        let id = only_item(&workspace);
        let sql = "UPDATE trash SET name = CAST('../../fora.txt' AS BLOB)";
        workspace.conn().execute(sql, []).unwrap();

        let result = workspace.restore_from_trash(id, None);

        assert!(matches!(
            result,
            Err(Error::InvalidName(InvalidName::ContainsSlash))
        ));
        assert_eq!(workspace.list_trash().unwrap().len(), 1);
    }

    #[test]
    fn trash_entry_whose_folder_is_a_symlink_is_refused() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Trabalho.pdf");
        workspace.trash_document(doc).unwrap();
        let id = only_item(&workspace);
        let folder = workspace.root().join(".folio/trash").join(id.to_string());
        let elsewhere = env.dir("Fora");
        fs::rename(folder.join("Trabalho.pdf"), elsewhere.join("Trabalho.pdf")).unwrap();
        fs::remove_dir(&folder).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &folder).unwrap();

        let result = workspace.restore_from_trash(id, None);

        assert!(matches!(result, Err(Error::TrashItemNotFound(found)) if found == id));
        assert!(elsewhere.join("Trabalho.pdf").exists());
    }
}
