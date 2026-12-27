use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::{AtomicBool, Ordering};

use uuid::Uuid;

use super::*;
use crate::workspace::test_env::TestEnv;
use crate::workspace::{FolioDirStore, WorkspaceState, WorkspaceStore};

#[test]
fn opening_same_root_again_reuses_the_open_workspace() {
    let env = TestEnv::new();
    let root = env.dir("Folio");
    let slot = WorkspaceSlot::default();
    let first = slot.open(&root, &env.services).unwrap();

    let again = slot.open(&root, &env.services).unwrap();

    assert!(Arc::ptr_eq(&first.workspace, &again.workspace));
    assert_eq!((first.fresh, again.fresh), (true, false));
}

#[test]
fn opening_last_workspace_again_reuses_the_open_workspace() {
    let env = TestEnv::new();
    let slot = WorkspaceSlot::default();
    let first = slot.open(&env.dir("Folio"), &env.services).unwrap();

    let again = slot.open_last(&env.services).unwrap().unwrap();

    assert!(Arc::ptr_eq(&first.workspace, &again.workspace));
    assert!(!again.fresh);
}

#[test]
fn opening_other_root_replaces_the_open_workspace_and_releases_its_lock() {
    let env = TestEnv::new();
    let (first, second) = (env.dir("Primeiro"), env.dir("Segundo"));
    let slot = WorkspaceSlot::default();
    drop(slot.open(&first, &env.services).unwrap());

    slot.open(&second, &env.services).unwrap();

    assert_eq!(slot.current().unwrap().root(), second);
    let reopened = Workspace::open(&first, &env.services).unwrap();
    assert_eq!(reopened.root(), first);
}

#[test]
fn opening_root_locked_by_another_instance_still_fails_with_workspace_in_use() {
    let env = TestEnv::new();
    let root = env.dir("Folio");
    let _elsewhere = Workspace::open(&root, &env.services).unwrap();
    let slot = WorkspaceSlot::default();

    let opened = slot.open(&root, &env.services);

    assert!(matches!(opened, Err(Error::WorkspaceInUse)));
}

#[test]
fn returning_to_a_workspace_still_held_reuses_it() {
    let env = TestEnv::new();
    let (first, second) = (env.dir("Primeiro"), env.dir("Segundo"));
    let slot = WorkspaceSlot::default();
    // A pass or a scan of the first one is still reading a file.
    let held = slot.open(&first, &env.services).unwrap().workspace;
    env.clock.set(2_000);
    slot.open(&second, &env.services).unwrap();
    env.clock.set(3_000);

    let back = slot.open(&first, &env.services);

    let back = back.map(|opened| {
        let same = Arc::ptr_eq(&held, &opened.workspace);
        let current = Arc::ptr_eq(&held, &slot.current().unwrap());
        (same, current, opened.fresh)
    });
    let last = Workspace::last_root(&env.services).unwrap();
    assert_eq!(
        (back.map_err(|e| e.to_string()), last),
        (Ok((true, true, true)), Some(first))
    );
}

#[test]
fn returning_to_a_workspace_keeps_the_temporary_files_in_use() {
    let env = TestEnv::new();
    let (first, second) = (env.dir("Primeiro"), env.dir("Segundo"));
    let slot = WorkspaceSlot::default();
    let held = slot.open(&first, &env.services).unwrap().workspace;
    // A conversion still writing into a folder of the first one.
    let temporary = first.join(".folio-tmp-abc123");
    fs::write(&temporary, b"half").unwrap();
    slot.open(&second, &env.services).unwrap();

    let back = slot.open(&first, &env.services).unwrap();
    scan(&back);
    let kept_on_return = temporary.exists();
    // Control: with nobody holding it, the next opening is a real one.
    drop((back, held, slot));
    let anew = WorkspaceSlot::default().open(&first, &env.services);
    scan(&anew.unwrap());

    assert_eq!((kept_on_return, temporary.exists()), (true, false));
}

fn scan(opened: &Opened) {
    let workspace = &opened.workspace;
    workspace.full_scan(opened.scan, &mut |_| {}).unwrap();
}

#[test]
fn a_workspace_recreated_on_disk_is_opened_anew() {
    let env = TestEnv::new();
    let (first, second) = (env.dir("Primeiro"), env.dir("Segundo"));
    let slot = WorkspaceSlot::default();
    let held = slot.open(&first, &env.services).unwrap().workspace;
    slot.open(&second, &env.services).unwrap();
    fs::remove_dir_all(&first).unwrap();
    env.dir("Primeiro");

    let back = slot.open(&first, &env.services).unwrap();

    let reused = Arc::ptr_eq(&held, &back.workspace);
    let database = first.join(FOLIO_DIR).join("folio.db").is_file();
    let cleans = back.scan.remove_temp_files;
    assert_eq!((reused, database, cleans), (false, true, true));
}

#[test]
fn returning_to_a_workspace_checks_it_as_an_opening_does() {
    let env = TestEnv::new();
    let (parent, child) = (env.dir("X"), env.dir("X/Filho"));
    let slot = WorkspaceSlot::default();
    let _held = slot.open(&child, &env.services).unwrap().workspace;
    env.clock.set(2_000);
    // Opening the parent makes it a workspace around the child.
    slot.open(&parent, &env.services).unwrap();
    env.clock.set(3_000);

    let back = slot.open(&child, &env.services);

    let refused = match back {
        Err(Error::NestedWorkspace { ancestor }) => Some(ancestor),
        _ => None,
    };
    let last = Workspace::last_root(&env.services).unwrap();
    assert_eq!((refused, last), (Some(parent.clone()), Some(parent)));
}

#[test]
fn the_open_workspace_recreated_on_disk_is_opened_anew() {
    let env = TestEnv::new();
    let root = env.dir("Folio");
    let slot = WorkspaceSlot::default();
    let first = slot.open(&root, &env.services).unwrap().workspace;
    fs::remove_dir_all(&root).unwrap();
    env.dir("Folio");

    let again = slot.open(&root, &env.services).unwrap();

    let reused = Arc::ptr_eq(&first, &again.workspace);
    let database = root.join(FOLIO_DIR).join("folio.db").is_file();
    assert_eq!((reused, again.fresh, database), (false, true, true));
    // Deleted and not made again: refused as ever, nothing created.
    fs::remove_dir_all(&root).unwrap();
    let gone = slot.open(&root, &env.services);
    assert!(matches!(gone, Err(Error::WorkspaceNotFound(path)) if path == root));
    assert!(!root.exists());
}

/// Leaves the root read only once opened the first time, so that the
/// default project cannot be made in it.
struct ReadOnlyOnce(AtomicBool);

impl WorkspaceStore for ReadOnlyOnce {
    fn open(&self, root: &Path, migrations: &[&str]) -> Result<WorkspaceState> {
        let state = FolioDirStore.open(root, migrations)?;
        if !self.0.swap(true, Ordering::SeqCst) {
            set_mode(root, 0o500);
        }
        Ok(state)
    }
}

fn set_mode(root: &Path, mode: u32) {
    fs::set_permissions(root, Permissions::from_mode(mode)).unwrap();
}

#[test]
fn a_workspace_whose_first_project_failed_is_scanned_on_the_next_try() {
    let mut env = TestEnv::new();
    env.services.store = Box::new(ReadOnlyOnce(AtomicBool::new(false)));
    let root = env.dir("Folio");
    let slot = WorkspaceSlot::default();

    let failed = slot.create(&root, &env.services, "Geral").map(drop);
    set_mode(&root, 0o700);
    let again = slot.create(&root, &env.services, "Geral").unwrap();

    let denied = matches!(failed, Err(Error::PermissionDenied(_) | Error::Io { .. }));
    let project = root.join("Geral").is_dir();
    assert_eq!((denied, again.fresh, project), (true, true, true));
}

#[test]
fn creating_root_makes_it_the_open_workspace() {
    let env = TestEnv::new();
    let root = env.services.home.join("Documentos/Folio");
    let slot = WorkspaceSlot::default();

    let created = slot.create(&root, &env.services, "Geral").unwrap();

    assert!(root.is_dir());
    assert!(Arc::ptr_eq(&created.workspace, &slot.current().unwrap()));
}

#[test]
fn switching_root_releases_the_open_workspace_before_opening_the_other() {
    let env = TestEnv::new();
    let first = env.dir("Primeiro");
    let slot = WorkspaceSlot::default();
    drop(slot.open(&first, &env.services).unwrap());

    let missing = slot.open(&env.home().join("Sumiu"), &env.services);

    assert!(matches!(missing, Err(Error::WorkspaceNotFound(_))));
    assert!(slot.current().is_none());
    let reopened = Workspace::open(&first, &env.services).unwrap();
    assert_eq!(reopened.root(), first);
}

fn project_names(workspace: &Workspace) -> Vec<String> {
    let dirs = workspace.list_dirs(None).unwrap();
    dirs.iter().map(|dir| dir.path.display()).collect()
}

#[test]
fn create_workspace_creates_default_project_in_empty_root() {
    let env = TestEnv::new();
    let root = env.home().join("Folio");
    let slot = WorkspaceSlot::default();

    let created = slot.create(&root, &env.services, "Geral").unwrap();

    assert_eq!(project_names(&created.workspace), ["Geral"]);
}

#[test]
fn create_workspace_skips_default_project_when_root_has_folders() {
    let env = TestEnv::new();
    let root = env.dir("Folio");
    env.dir("Folio/Trabalho");
    let slot = WorkspaceSlot::default();

    let created = slot.create(&root, &env.services, "Geral").unwrap();

    assert_eq!(project_names(&created.workspace), ["Trabalho"]);
}

#[test]
fn open_workspace_never_creates_default_project() {
    let env = TestEnv::new();
    let slot = WorkspaceSlot::default();

    let opened = slot.open(&env.dir("Folio"), &env.services).unwrap();

    assert!(project_names(&opened.workspace).is_empty());
}

#[test]
fn create_workspace_refuses_invalid_default_project_name_before_touching_disk() {
    let env = TestEnv::new();
    let root = env.home().join("Folio");
    let slot = WorkspaceSlot::default();

    let result = slot.create(&root, &env.services, "a/b");

    assert!(matches!(result, Err(Error::InvalidName(_))));
    assert!(!root.exists());
}

#[test]
fn create_workspace_skips_default_project_when_a_file_has_the_name() {
    let env = TestEnv::new();
    let root = env.dir("Folio");
    std::fs::write(root.join("Geral"), b"meu arquivo").unwrap();
    let slot = WorkspaceSlot::default();

    let created = slot.create(&root, &env.services, "Geral").unwrap();

    assert!(project_names(&created.workspace).is_empty());
    assert_eq!(std::fs::read(root.join("Geral")).unwrap(), b"meu arquivo");
}

#[test]
fn open_default_opens_the_default_dir_when_it_is_a_workspace() {
    let env = TestEnv::new();
    let root = env.dir("Folio");
    drop(Workspace::open(&root, &env.services).unwrap());
    let slot = WorkspaceSlot::default();

    let opened = slot.open_default(&root, &env.services).unwrap();

    assert_eq!(opened.map(|o| o.workspace.root().to_path_buf()), Some(root));
}

#[test]
fn open_default_returns_none_when_the_default_dir_is_not_a_workspace() {
    let env = TestEnv::new();
    let root = env.dir("Folio");
    let slot = WorkspaceSlot::default();

    let opened = slot.open_default(&root, &env.services).unwrap();

    assert!(opened.is_none());
    assert!(!root.join(".folio").exists());
}

#[test]
fn a_workspace_whose_lock_file_was_deleted_is_still_the_same() {
    let env = TestEnv::new();
    let root = env.dir("Folio");
    let slot = WorkspaceSlot::default();
    let first = slot.open(&root, &env.services).unwrap().workspace;
    fs::remove_file(root.join(FOLIO_DIR).join("lock")).unwrap();

    let again = slot.open(&root, &env.services).unwrap();

    let same = Arc::ptr_eq(&first, &again.workspace);
    assert_eq!((same, again.fresh), (true, false));
}

#[test]
fn a_workspace_whose_database_was_replaced_is_not_reused() {
    let env = TestEnv::new();
    let (root, copy) = (env.dir("Folio"), env.dir("Copia"));
    let restored = Workspace::open(&copy, &env.services).unwrap().id();
    let slot = WorkspaceSlot::default();
    slot.open(&root, &env.services).unwrap();
    // A backup restored over the database of the open workspace.
    let database = |root: &Path| root.join(FOLIO_DIR).join("folio.db");
    fs::rename(database(&copy), database(&root)).unwrap();

    let again = slot.open(&root, &env.services).unwrap();

    assert_eq!((again.fresh, again.workspace.id()), (true, restored));
}

#[test]
fn returning_to_a_workspace_refuses_a_linked_state_folder() {
    let env = TestEnv::new();
    let (first, second) = (env.dir("Primeiro"), env.dir("Segundo"));
    let target = env.dir("Fora");
    fs::write(target.join("meu.txt"), b"fica").unwrap();
    let slot = WorkspaceSlot::default();
    let _held = slot.open(&first, &env.services).unwrap().workspace;
    slot.open(&second, &env.services).unwrap();
    let trash = first.join(FOLIO_DIR).join("trash");
    std::os::unix::fs::symlink(&target, &trash).unwrap();

    let back = slot.open(&first, &env.services);

    let refused = match back {
        Err(Error::UnsafeStateDir(path)) => Some(path),
        _ => None,
    };
    let kept = fs::read(target.join("meu.txt")).unwrap();
    assert_eq!((refused, kept), (Some(trash), b"fica".to_vec()));
}

fn execute(workspace: &Workspace, sql: &str) {
    workspace.conn().execute_batch(sql).unwrap();
}

/// A closed workspace in `dir` with a table of its own: the backup.
fn backup_in(env: &TestEnv, dir: &Path) -> Uuid {
    let backup = Workspace::open(dir, &env.services).unwrap();
    execute(&backup, "CREATE TABLE mine AS SELECT 'restored' AS name");
    backup.id()
}

/// Which of the tables of the backup and of the late write are there, and
/// what the backup's one holds.
fn contents(workspace: &Workspace) -> (Option<String>, Option<String>) {
    let tables = "SELECT group_concat(name) FROM
                  (SELECT name FROM sqlite_master WHERE name IN ('mine', 'late') ORDER BY name)";
    let conn = workspace.conn();
    let tables = conn.query_row(tables, [], |row| row.get(0)).unwrap();
    let name = conn.query_row("SELECT name FROM mine", [], |row| row.get(0));
    (tables, name.ok())
}

#[test]
fn a_replaced_database_is_safe_from_a_workspace_let_go_later() {
    let env = TestEnv::new();
    let (root, copy) = (env.dir("Folio"), env.dir("Copia"));
    let restored = backup_in(&env, &copy);
    let slot = WorkspaceSlot::default();
    // A scan still holds the workspace when the backup is restored over it.
    let held = slot.open(&root, &env.services).unwrap().workspace;
    let database = |root: &Path| root.join(FOLIO_DIR).join("folio.db");
    fs::rename(database(&copy), database(&root)).unwrap();
    let refused = slot.open(&root, &env.services);
    assert!(matches!(refused, Err(Error::WorkspaceInUse)));
    execute(
        &held,
        "CREATE TABLE late AS SELECT zeroblob(20000) AS bytes",
    );
    drop(held);

    let again = slot.open(&root, &env.services).unwrap().workspace;

    let expected = (Some("mine".to_string()), Some("restored".to_string()));
    assert_eq!((again.id(), contents(&again)), (restored, expected));
}
