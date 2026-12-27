use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::paths::Location;
use crate::workspace::test_env::TestEnv;

#[test]
fn open_fails_with_workspace_not_found_when_dir_is_missing() {
    let env = TestEnv::new();
    let missing = env.home().join("Sumiu");

    let result = Workspace::open(&missing, &env.services);

    assert!(matches!(result, Err(Error::WorkspaceNotFound(path)) if path == missing));
}

#[test]
fn open_fails_with_workspace_not_found_when_path_is_a_file() {
    let env = TestEnv::new();
    let file = env.home().join("arquivo.txt");
    fs::write(&file, "não é diretório").unwrap();

    let result = Workspace::open(&file, &env.services);

    assert!(matches!(result, Err(Error::WorkspaceNotFound(path)) if path == file));
}

#[test]
fn open_fails_with_permission_denied_when_dir_is_read_only() {
    let env = TestEnv::new();
    let read_only = env.dir("SoLeitura");
    fs::set_permissions(&read_only, fs::Permissions::from_mode(0o555)).unwrap();

    let result = Workspace::open(&read_only, &env.services);

    assert!(matches!(result, Err(Error::PermissionDenied(path)) if path == read_only));
}

#[test]
fn open_refuses_filesystem_root() {
    let env = TestEnv::new();

    let result = Workspace::open(Path::new("/"), &env.services);

    assert!(matches!(result, Err(Error::ForbiddenRoot(path)) if path == Path::new("/")));
}

#[test]
fn open_refuses_a_directory_everyone_can_write_in() {
    let env = TestEnv::new();
    let shared = env.dir("Compartilhada");
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o777)).unwrap();

    let result = Workspace::open(&shared, &env.services);

    assert!(matches!(result, Err(Error::WorldWritableRoot(path)) if path == shared));
}

#[test]
fn open_refuses_a_world_writable_directory_even_with_the_sticky_bit() {
    let env = TestEnv::new();
    let sticky = env.dir("Sticky");
    fs::set_permissions(&sticky, fs::Permissions::from_mode(0o1777)).unwrap();

    let result = Workspace::open(&sticky, &env.services);

    assert!(matches!(result, Err(Error::WorldWritableRoot(path)) if path == sticky));
}

#[test]
fn open_accepts_a_directory_only_the_group_can_read() {
    let env = TestEnv::new();
    let plain = env.dir("Normal");
    fs::set_permissions(&plain, fs::Permissions::from_mode(0o755)).unwrap();

    let result = Workspace::open(&plain, &env.services);

    assert!(result.is_ok_and(|workspace| workspace.root() == plain));
}

#[test]
fn open_refuses_other_spellings_of_the_filesystem_root() {
    let env = TestEnv::new();

    let spellings = ["/..", "/../..", "/./", "/tmp/.."].map(Path::new);

    for spelling in spellings {
        let result = Workspace::open(spelling, &env.services);
        assert!(
            matches!(result, Err(Error::ForbiddenRoot(_))),
            "{spelling:?} was not refused as the root"
        );
    }
}

#[test]
fn open_refuses_home_dir() {
    let env = TestEnv::new();
    let home = env.home().to_path_buf();

    let result = Workspace::open(&home, &env.services);

    assert!(matches!(result, Err(Error::ForbiddenRoot(path)) if path == home));
}

#[test]
fn open_refuses_dir_inside_another_workspace_naming_the_ancestor() {
    let env = TestEnv::new();
    let outer = env.dir("Folio");
    fs::create_dir(outer.join(".folio")).unwrap();
    let inner = env.dir("Folio/Faculdade/TCC");

    let result = Workspace::open(&inner, &env.services);

    assert!(matches!(result, Err(Error::NestedWorkspace { ancestor }) if ancestor == outer));
}

/// A workspace root whose `.folio` is a symlink to `elsewhere`, a
/// directory with a `tmp/` of its own.
fn root_with_linked_state(env: &TestEnv, link_target: &Path) -> (PathBuf, PathBuf) {
    let elsewhere = env.dir("Elsewhere");
    fs::create_dir(elsewhere.join("tmp")).unwrap();
    fs::write(elsewhere.join("tmp/precious.txt"), "keep").unwrap();
    let root = env.dir("Shared");
    std::os::unix::fs::symlink(link_target, root.join(".folio")).unwrap();
    (root, elsewhere)
}

#[test]
fn opening_fails_when_folio_dir_is_a_symlink() {
    let env = TestEnv::new();
    let elsewhere = env.home().join("Elsewhere");
    let (root, _) = root_with_linked_state(&env, &elsewhere);

    let result = Workspace::open(&root, &env.services);

    let link = root.join(".folio");
    assert!(matches!(result, Err(Error::UnsafeStateDir(path)) if path == link));
    assert!(elsewhere.join("tmp/precious.txt").is_file());
    assert!(!elsewhere.join("folio.db").exists());
}

#[test]
fn opening_fails_when_folio_dir_is_a_relative_symlink() {
    let env = TestEnv::new();
    let (root, elsewhere) = root_with_linked_state(&env, Path::new("../Elsewhere"));

    let result = Workspace::open(&root, &env.services);

    let link = root.join(".folio");
    assert!(matches!(result, Err(Error::UnsafeStateDir(path)) if path == link));
    assert!(elsewhere.join("tmp/precious.txt").is_file());
}

#[test]
fn opening_fails_when_folio_tmp_is_a_symlink() {
    let env = TestEnv::new();
    let elsewhere = env.dir("Elsewhere");
    fs::write(elsewhere.join("precious.txt"), "keep").unwrap();
    let root = env.dir("Shared");
    fs::create_dir(root.join(".folio")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, root.join(".folio/tmp")).unwrap();

    let result = Workspace::open(&root, &env.services);

    let link = root.join(".folio/tmp");
    assert!(matches!(result, Err(Error::UnsafeStateDir(path)) if path == link));
    assert!(elsewhere.join("precious.txt").is_file());
}

#[test]
fn opening_fails_when_trash_dir_is_a_symlink() {
    let env = TestEnv::new();
    let elsewhere = env.dir("Elsewhere");
    let item = elsewhere.join("00000000-0000-0000-0000-000000000001");
    fs::create_dir(&item).unwrap();
    fs::write(item.join("precious.txt"), "keep").unwrap();
    let root = env.dir("Shared");
    fs::create_dir(root.join(".folio")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, root.join(".folio/trash")).unwrap();

    let result = Workspace::open(&root, &env.services);

    let link = root.join(".folio/trash");
    assert!(matches!(result, Err(Error::UnsafeStateDir(path)) if path == link));
    assert!(item.join("precious.txt").is_file());
}

#[test]
fn symlinked_folio_dir_above_does_not_count_as_enclosing_workspace() {
    let env = TestEnv::new();
    let outer = env.dir("Folio");
    std::os::unix::fs::symlink(env.dir("Elsewhere"), outer.join(".folio")).unwrap();
    let inner = env.dir("Folio/Faculdade");

    let result = Workspace::open(&inner, &env.services);

    assert!(result.is_ok_and(|workspace| workspace.root() == inner));
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn open_creates_folio_dir_and_tmp_private_to_the_owner() {
    let env = TestEnv::new();

    let workspace = env.open_workspace();

    let folio = workspace.root().join(".folio");
    assert_eq!((mode(&folio), mode(&folio.join("tmp"))), (0o700, 0o700));
}

#[test]
fn open_creates_lock_and_database_private_to_the_owner() {
    let env = TestEnv::new();

    let workspace = env.open_workspace();

    let folio = workspace.root().join(".folio");
    let files = ["lock", "folio.db", "folio.db-wal", "folio.db-shm"];
    assert_eq!(files.map(|name| mode(&folio.join(name))), [0o600; 4]);
}

#[test]
fn opening_tightens_state_left_open_by_an_older_version() {
    let env = TestEnv::new();
    drop(env.open_workspace());
    let folio = env.home().join("Folio/.folio");
    fs::set_permissions(&folio, fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(folio.join("folio.db"), fs::Permissions::from_mode(0o644)).unwrap();

    drop(env.open_workspace());

    assert_eq!(
        (mode(&folio), mode(&folio.join("folio.db"))),
        (0o700, 0o600)
    );
}

#[test]
fn open_creates_folio_dir_tmp_and_database() {
    let env = TestEnv::new();

    let workspace = env.open_workspace();

    let folio = workspace.root().join(".folio");
    assert!(folio.join("tmp").is_dir());
    assert!(folio.join("folio.db").is_file());
}

#[test]
fn opening_new_workspace_records_its_id_and_creation_date() {
    let env = TestEnv::new();

    let workspace = env.open_workspace();

    assert_eq!(
        (workspace.id(), workspace.created_at()),
        (Uuid::from_u128(1), 1_000)
    );
}

#[test]
fn reopening_workspace_keeps_its_id() {
    let env = TestEnv::new();
    drop(env.open_workspace());
    env.clock.set(9_000);

    let reopened = env.open_workspace();

    assert_eq!(
        (reopened.id(), reopened.created_at()),
        (Uuid::from_u128(1), 1_000)
    );
}

#[test]
fn open_fails_with_workspace_in_use_when_already_open() {
    let env = TestEnv::new();
    let _first = env.open_workspace();

    let second = Workspace::open(&env.home().join("Folio"), &env.services);

    assert!(matches!(second, Err(Error::WorkspaceInUse)));
}

#[test]
fn dropping_workspace_releases_its_lock() {
    let env = TestEnv::new();
    drop(env.open_workspace());

    let reopened = Workspace::open(&env.home().join("Folio"), &env.services);

    assert!(reopened.is_ok_and(|workspace| workspace.root() == env.home().join("Folio")));
}

#[test]
fn open_registers_workspace_in_global_db() {
    let env = TestEnv::new();

    let workspace = env.open_workspace();

    let last = env
        .services
        .global
        .last_opened_workspace()
        .unwrap()
        .unwrap();
    assert_eq!(
        last.location,
        Location::Path(workspace.root().to_path_buf())
    );
}

fn recent_locations(env: &TestEnv) -> Vec<Location> {
    let recent = env.services.global.recent_workspaces().unwrap();
    recent.into_iter().map(|known| known.location).collect()
}

#[test]
fn failed_open_keeps_workspace_in_recent_list() {
    let env = TestEnv::new();
    let root = env.open_workspace().root().to_path_buf();
    fs::remove_dir_all(&root).unwrap();

    let result = Workspace::open(&root, &env.services);

    assert!(matches!(result, Err(Error::WorkspaceNotFound(_))));
    assert_eq!(recent_locations(&env), [Location::Path(root)]);
}

#[test]
fn forgetting_workspace_removes_it_from_recent_list_without_touching_disk() {
    let env = TestEnv::new();
    let root = env.open_workspace().root().to_path_buf();
    let known = env
        .services
        .global
        .last_opened_workspace()
        .unwrap()
        .unwrap();

    env.services.global.forget_workspace(known.id).unwrap();

    assert_eq!(recent_locations(&env), []);
    assert!(root.join(".folio/folio.db").is_file());
}

#[test]
fn open_reports_recovery_when_workspace_db_was_corrupt() {
    let env = TestEnv::new();
    let root = env.open_workspace().root().to_path_buf();
    fs::write(root.join(".folio/folio.db"), "corrompido").unwrap();

    let workspace = env.open_workspace();

    assert!(workspace.recovered());
}
