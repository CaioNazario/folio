//! Items in `.folio/trash/` that the table does not know (spec 11,
//! "Reconhecimento de órfãos"): the database was lost, so the folders on disk
//! are what is left of the trash.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use uuid::Uuid;

use super::{TrashKind, TrashOrigin};
use crate::paths::os_bytes;
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// Registers again the item folders of `.folio/trash/` that have no row.
    /// Returns how many were found.
    pub(crate) fn adopt_orphan_trash(&self) -> Result<u64> {
        let Ok(folders) = fs::read_dir(self.trash_dir()) else {
            return Ok(0);
        };
        let mut found = 0;
        for folder in folders.flatten() {
            found += u64::from(self.adopt_if_orphan(&folder.path())?);
        }
        Ok(found)
    }

    /// Registers `folder` when it is a plain `<uuid>` folder holding one
    /// item that the table does not list.
    fn adopt_if_orphan(&self, folder: &Path) -> Result<bool> {
        let Some(id) = uuid_named(folder) else {
            return Ok(false);
        };
        let plain = fs::symlink_metadata(folder).is_ok_and(|meta| meta.is_dir());
        if !plain || self.is_listed(id)? {
            return Ok(false);
        }
        let Some(item) = single_entry(folder) else {
            return Ok(false);
        };
        self.record_orphan(id, folder, &item)?;
        Ok(true)
    }

    fn is_listed(&self, id: Uuid) -> Result<bool> {
        let sql = "SELECT count(*) FROM trash WHERE id = ?1";
        let found = self
            .conn()
            .query_row(sql, [id.to_string()], |row| row.get::<_, i64>(0));
        Ok(found.map_err(|e| self.db_error(e))? > 0)
    }

    /// The path of the original is lost: the item restores to the root.
    fn record_orphan(&self, id: Uuid, folder: &Path, item: &Path) -> Result<()> {
        let name = os_bytes::as_bytes(item.file_name().unwrap_or_default()).to_vec();
        let sql = "INSERT INTO trash (id, original_path, kind, origin, name, deleted_at)
                   VALUES (?1, NULL, ?2, ?3, ?4, ?5)";
        let (kind, origin) = (kind_of(item).as_str(), TrashOrigin::Workspace.as_str());
        let params = (
            id.to_string(),
            kind,
            origin,
            name,
            self.modified_millis(folder),
        );
        let inserted = self.conn().execute(sql, params);
        inserted
            .map(drop)
            .map_err(|e| Error::database(self.root(), e))
    }

    /// When `path` was last changed, or now when the disk does not say.
    fn modified_millis(&self, path: &Path) -> i64 {
        let modified = fs::metadata(path).and_then(|meta| meta.modified()).ok();
        let since = modified.and_then(|time| time.duration_since(UNIX_EPOCH).ok());
        since.map_or_else(|| self.clock.now_millis(), |d| d.as_millis() as i64)
    }
}

/// A folder is a `Dir`; a file, or a link, is a `Document`.
fn kind_of(item: &Path) -> TrashKind {
    if fs::symlink_metadata(item).is_ok_and(|meta| meta.is_dir()) {
        TrashKind::Dir
    } else {
        TrashKind::Document
    }
}

/// The uuid a folder is named after, if the name is a canonical uuid.
fn uuid_named(folder: &Path) -> Option<Uuid> {
    let name = folder.file_name()?.to_str()?;
    Uuid::parse_str(name)
        .ok()
        .filter(|id| id.to_string() == name)
}

/// The only entry of `folder`: what the trash puts in each item folder.
fn single_entry(folder: &Path) -> Option<PathBuf> {
    let mut entries = fs::read_dir(folder).ok()?.flatten();
    let first = entries.next()?;
    entries.next().is_none().then(|| first.path())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::folio_trash::test_support::indexed;
    use crate::workspace::test_env::TestEnv;

    /// Deletes the workspace database, as if it had been lost.
    fn lose_database(root: &std::path::Path) {
        for file in fs::read_dir(root.join(".folio")).unwrap() {
            let path = file.unwrap().path();
            if path.to_string_lossy().contains("folio.db") {
                fs::remove_file(path).unwrap();
            }
        }
    }

    #[test]
    fn trash_survives_a_lost_database() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        workspace.trash_document(doc).unwrap();
        let root = workspace.root().to_path_buf();
        drop(workspace);
        lose_database(&root);

        let workspace = env.open_workspace();

        let items = workspace.list_trash().unwrap();
        let found: Vec<_> = items
            .iter()
            .map(|i| (&i.name[..], i.original_path.clone()))
            .collect();
        assert_eq!(found, [("Trabalho.pdf", None)]);
    }

    #[test]
    fn orphan_scan_ignores_entries_that_are_not_uuid_folders() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let trash = workspace.root().join(".folio/trash");
        fs::create_dir_all(trash.join("nao-e-uuid")).unwrap();
        fs::write(trash.join("solto.txt"), "meu").unwrap();

        let found = workspace.adopt_orphan_trash().unwrap();

        assert_eq!((found, workspace.list_trash().unwrap().len()), (0, 0));
        assert!(trash.join("nao-e-uuid").is_dir() && trash.join("solto.txt").is_file());
    }
}
