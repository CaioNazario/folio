//! Workspace state in the app's internal storage (spec 02, `WorkspaceStore`,
//! "Armazenamento interno do app"): Android, where the workspace may live in
//! shared storage that keeps no Unix permissions.

use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use super::store::{WorkspaceState, WorkspaceStore, create_dir_if_missing, refuse_symlink};
use super::validate::FOLIO_DIR;
use crate::db::open_database;
use crate::integrity::{WorkspaceGuard, ensure_private_file};
use crate::{Error, Result};

/// `folio.db` and `lock` in `<app data>/workspaces/<key>/`; only `tmp/` and
/// `trash/` stay in `<workspace>/.folio/`, next to the documents.
pub struct AppStorageStore {
    workspaces_dir: PathBuf,
}

impl AppStorageStore {
    /// A store keeping each workspace's state under `app_data_dir`.
    pub fn new(app_data_dir: &Path) -> Self {
        Self {
            workspaces_dir: app_data_dir.join("workspaces"),
        }
    }

    /// `<app data>/workspaces/<key>/`, the key being the BLAKE3 of the bytes
    /// of the canonical root, so the same folder always finds its state.
    pub(super) fn state_dir(&self, root: &Path) -> Result<PathBuf> {
        let canonical = fs::canonicalize(root).map_err(|e| Error::io(root, e))?;
        let key = blake3::hash(canonical.as_os_str().as_bytes()).to_hex();
        Ok(self.workspaces_dir.join(key.as_str()))
    }

    /// Takes the lock of the workspace at `root` and empties its `tmp/`; while
    /// the guard lives, nothing else opens or moves the workspace. Also
    /// returns its state dir.
    pub(super) fn hold(&self, root: &Path) -> Result<(WorkspaceGuard, PathBuf)> {
        let state_dir = self.state_dir(root)?;
        create_dir_if_missing(&self.workspaces_dir)?;
        create_dir_if_missing(&state_dir)?;
        let folio = root.join(FOLIO_DIR);
        create_dir_if_missing(&folio)?;
        refuse_symlink(&folio.join("tmp"))?;
        let guard = WorkspaceGuard::acquire_split(&state_dir.join("lock"), folio.join("tmp"))?;
        Ok((guard, state_dir))
    }
}

impl WorkspaceStore for AppStorageStore {
    fn open(&self, root: &Path, migrations: &[&str]) -> Result<WorkspaceState> {
        let (guard, state_dir) = self.hold(root)?;
        let db_path = state_dir.join("folio.db");
        ensure_private_file(&db_path).map_err(|e| Error::io(&db_path, e))?;
        let db = open_database(&db_path, migrations)?;
        Ok(WorkspaceState { db, guard })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    struct Dirs {
        workspace: TempDir,
        app_data: TempDir,
    }

    fn dirs() -> Dirs {
        Dirs {
            workspace: tempfile::tempdir().unwrap(),
            app_data: tempfile::tempdir().unwrap(),
        }
    }

    fn store_for(dirs: &Dirs) -> AppStorageStore {
        AppStorageStore::new(dirs.app_data.path())
    }

    fn open(dirs: &Dirs) -> WorkspaceState {
        store_for(dirs).open(dirs.workspace.path(), &[]).unwrap()
    }

    fn mark(state: &WorkspaceState) {
        state
            .db
            .conn
            .execute("CREATE TABLE marker (x)", [])
            .unwrap();
    }

    fn has_marker(state: &WorkspaceState) -> bool {
        let sql = "SELECT count(*) FROM sqlite_master WHERE name = 'marker'";
        let count: i64 = state.db.conn.query_row(sql, [], |row| row.get(0)).unwrap();
        count == 1
    }

    /// The one `<app data>/workspaces/<key>/` directory.
    fn only_state_dir(app_data: &Path) -> PathBuf {
        let mut entries = fs::read_dir(app_data.join("workspaces")).unwrap();
        let dir = entries.next().unwrap().unwrap().path();
        assert!(entries.next().is_none());
        dir
    }

    #[test]
    fn app_storage_store_keeps_database_and_lock_outside_the_workspace() {
        let dirs = dirs();

        let _state = open(&dirs);

        let state_dir = only_state_dir(dirs.app_data.path());
        let folio = dirs.workspace.path().join(".folio");
        assert!(state_dir.join("folio.db").is_file() && state_dir.join("lock").is_file());
        assert!(!folio.join("folio.db").exists() && !folio.join("lock").exists());
    }

    #[test]
    fn app_storage_store_keeps_tmp_inside_the_workspace() {
        let dirs = dirs();

        let state = open(&dirs);

        let tmp = dirs.workspace.path().join(".folio").join("tmp");
        assert_eq!(state.guard.tmp_dir(), tmp);
        assert!(tmp.is_dir());
    }

    #[test]
    fn app_storage_store_refuses_a_symlinked_tmp() {
        let dirs = dirs();
        let elsewhere = dirs.app_data.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::write(elsewhere.join("precious.txt"), "keep").unwrap();
        let folio = dirs.workspace.path().join(".folio");
        fs::create_dir(&folio).unwrap();
        std::os::unix::fs::symlink(&elsewhere, folio.join("tmp")).unwrap();
        let store = store_for(&dirs);

        let result = store.open(dirs.workspace.path(), &[]);

        let link = folio.join("tmp");
        assert!(matches!(result, Err(Error::UnsafeStateDir(path)) if path == link));
        assert!(elsewhere.join("precious.txt").is_file());
    }

    #[test]
    fn app_storage_store_reopens_the_same_database_for_the_same_workspace() {
        let dirs = dirs();
        let store = store_for(&dirs);
        mark(&store.open(dirs.workspace.path(), &[]).unwrap());

        let reopened = store.open(&dirs.workspace.path().join("."), &[]).unwrap();

        assert!(has_marker(&reopened));
    }

    #[test]
    fn app_storage_store_keeps_separate_databases_for_different_workspaces() {
        let dirs = dirs();
        let other = tempfile::tempdir().unwrap();
        let store = store_for(&dirs);
        mark(&store.open(dirs.workspace.path(), &[]).unwrap());

        let other_state = store.open(other.path(), &[]).unwrap();

        assert!(!has_marker(&other_state));
    }

    #[test]
    fn app_storage_store_ignores_a_folio_db_planted_in_the_workspace() {
        let dirs = dirs();
        let folio = dirs.workspace.path().join(".folio");
        fs::create_dir(&folio).unwrap();
        let planted = folio.join("folio.db");
        rusqlite::Connection::open(&planted)
            .unwrap()
            .execute("CREATE TABLE marker (x)", [])
            .unwrap();
        let planted_bytes = fs::read(&planted).unwrap();

        let state = open(&dirs);

        assert!(!has_marker(&state));
        assert_eq!(fs::read(&planted).unwrap(), planted_bytes);
    }

    #[test]
    fn app_storage_store_refuses_a_second_open_while_locked() {
        let dirs = dirs();
        let _first = open(&dirs);
        let store = store_for(&dirs);

        let second = store.open(dirs.workspace.path(), &[]);

        assert!(matches!(second, Err(Error::WorkspaceInUse)));
    }
}
