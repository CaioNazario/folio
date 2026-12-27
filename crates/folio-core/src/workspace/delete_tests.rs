//! What the index knows of the documents of a folder deleted through Folio.

use std::fs;
use std::path::PathBuf;

use crate::documents::test_docs::write_doc;
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

fn rel(text: &str) -> RelativePath {
    RelativePath::from_bytes(text).unwrap()
}

fn indexed(workspace: &Workspace, path: &str) -> uuid::Uuid {
    let path = write_doc(workspace, path, b"# nota");
    workspace.index_file(&path).unwrap().unwrap().id
}

fn listed(workspace: &Workspace) -> Vec<String> {
    let docs = workspace.documents_inside(None).unwrap();
    docs.into_iter().map(|doc| doc.path.display()).collect()
}

#[test]
fn documents_of_a_deleted_folder_are_missing_at_once() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    for path in [
        "Aula/Nota.md",
        "Aula/Semana/Um.md",
        "Aulas/Outra.md",
        "Fica.md",
    ] {
        indexed(&workspace, path);
    }

    workspace.delete_dir(&rel("Aula")).unwrap();

    assert_eq!(listed(&workspace), ["Aulas/Outra.md", "Fica.md"]);
}

#[test]
fn a_folder_restored_after_another_took_its_name_keeps_its_documents() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "Aula/Nota.md");
    workspace.add_favorite_document(id).unwrap();
    workspace.delete_dir(&rel("Aula")).unwrap();
    let other = workspace.create_project("Outra").unwrap();
    workspace.rename_dir(&other, "Aula").unwrap();

    let trashed = workspace.list_trash().unwrap()[0].id.parse().unwrap();
    workspace.restore_from_trash(trashed, None).unwrap();

    let path = workspace.document(id).map(|doc| doc.path);
    let favorites = workspace.favorites().unwrap();
    let favorites: Vec<_> = favorites.into_iter().map(|f| f.name).collect();
    assert_eq!(
        (path.map_err(|e| e.to_string()), favorites),
        (Ok(rel("Aula (1)/Nota.md")), vec!["Nota.md".to_string()])
    );
}

/// Gives the permissions of a folder back on drop, so the temporary directory
/// can be removed even when the test fails.
#[cfg(unix)]
struct Unlocked(Vec<PathBuf>);

#[cfg(unix)]
impl Drop for Unlocked {
    fn drop(&mut self) {
        for folder in &self.0 {
            let _ = set_mode(folder, 0o755);
        }
    }
}

#[cfg(unix)]
fn set_mode(folder: &std::path::Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(folder, fs::Permissions::from_mode(mode))
}

/// `Aula`, with documents in the subfolder that is going to be locked; the
/// favorite is one of them, and `Antiga.md` was trashed on its own.
#[cfg(unix)]
fn with_a_folder_to_lock(workspace: &Workspace) {
    let old = indexed(workspace, "Aula/Trancada/Antiga.md");
    workspace.trash_document(old).unwrap();
    let id = indexed(workspace, "Aula/Trancada/Um.md");
    workspace.add_favorite_document(id).unwrap();
    indexed(workspace, "Aula/Trancada/Funda/Dois.md");
    indexed(workspace, "Aula/Zeta/Tres.md");
}

fn restore_the_folder(workspace: &Workspace) {
    let items = workspace.list_trash().unwrap();
    let folder = items.iter().find(|item| item.name == "Aula").unwrap();
    let folder = folder.id.parse().unwrap();
    workspace.restore_from_trash(folder, None).unwrap();
}

/// What is listed, and how many favorites there are, after `Aula`, with an
/// unreadable subfolder, is deleted and restored as `restored_as`.
#[cfg(unix)]
fn restored_with_a_locked_folder(restored_as: &str) -> (Vec<String>, usize) {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    with_a_folder_to_lock(&workspace);
    let locked = workspace.root().join("Aula/Trancada");
    let restored = workspace.root().join(restored_as).join("Trancada");
    let _unlocked = Unlocked(vec![locked.clone(), restored]);
    set_mode(&locked, 0o000).unwrap();
    env.clock.set(2_000);
    workspace.delete_dir(&rel("Aula")).unwrap();
    if restored_as != "Aula" {
        // A folder made outside Folio takes the name.
        env.dir("Folio/Aula");
    }
    restore_the_folder(&workspace);
    (listed(&workspace), workspace.favorites().unwrap().len())
}

#[cfg(unix)]
#[test]
fn a_restored_folder_with_an_unreadable_subfolder_gets_its_documents_back() {
    let found = [
        restored_with_a_locked_folder("Aula"),
        restored_with_a_locked_folder("Aula (1)"),
    ];

    let under = |folder: &str| {
        let docs = ["Trancada/Funda/Dois.md", "Trancada/Um.md", "Zeta/Tres.md"];
        (docs.map(|doc| format!("{folder}/{doc}")).to_vec(), 1)
    };
    assert_eq!(found, [under("Aula"), under("Aula (1)")]);
}

#[cfg(unix)]
#[test]
fn a_folder_outside_the_workspace_is_never_sent_to_the_trash() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let outside = env.dir("Fora");
    env.dir("Fora/Fotos");
    fs::write(outside.join("Fotos/foto.md"), b"minha").unwrap();
    std::os::unix::fs::symlink(&outside, workspace.root().join("Elo")).unwrap();

    let deleted = workspace.delete_dir(&rel("Elo/Fotos"));

    let found = (
        format!("{deleted:?}"),
        fs::read(outside.join("Fotos/foto.md")).ok(),
        workspace.list_trash().unwrap().len(),
    );
    let expected = (
        "Err(OutsideWorkspace)".to_string(),
        Some(b"minha".to_vec()),
        0,
    );
    assert_eq!(found, expected);
}

#[test]
fn restoring_a_folder_leaves_another_workspace_inside_it_alone() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, "Aula/Nota.md");
    write_doc(
        &workspace,
        "Aula/Copiado/.folio/folio.db",
        b"outro workspace",
    );
    write_doc(&workspace, "Aula/Copiado/Dele.md", b"de outro workspace");
    workspace.delete_dir(&rel("Aula")).unwrap();
    let folder = workspace.list_trash().unwrap()[0].id.parse().unwrap();

    workspace.restore_from_trash(folder, None).unwrap();

    assert_eq!(listed(&workspace), ["Aula/Nota.md"]);
}

#[cfg(unix)]
#[test]
fn a_restored_folder_does_not_list_what_had_already_left() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, "Aula/Semana/Um.md");
    indexed(&workspace, "Aula/Trancada/Dois.md");
    let root = workspace.root().to_path_buf();
    let _unlocked = Unlocked(vec![root.join("Aula/Trancada")]);
    // Outside Folio, and no scan sees it before the folder is deleted.
    fs::remove_dir_all(root.join("Aula/Semana")).unwrap();
    set_mode(&root.join("Aula/Trancada"), 0o000).unwrap();
    workspace.delete_dir(&rel("Aula")).unwrap();

    restore_the_folder(&workspace);

    assert_eq!(listed(&workspace), ["Aula/Trancada/Dois.md"]);
}

/// `Aula/Nota.md` indexed, and then `Aula` moved out of the workspace with a
/// link left in its place. Returns its id and where the file is now.
#[cfg(unix)]
fn with_a_document_led_outside(env: &TestEnv, workspace: &Workspace) -> (uuid::Uuid, PathBuf) {
    let id = indexed(workspace, "Aula/Nota.md");
    let outside = env.dir("Fora").join("Aula");
    let inside = workspace.root().join("Aula");
    fs::rename(&inside, &outside).unwrap();
    std::os::unix::fs::symlink(&outside, &inside).unwrap();
    (id, outside.join("Nota.md"))
}

#[cfg(unix)]
#[test]
fn a_document_outside_the_workspace_is_never_sent_to_the_trash() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let (id, file) = with_a_document_led_outside(&env, &workspace);

    let trashed = workspace.trash_document(id);

    let found = (
        format!("{trashed:?}"),
        fs::read(file).ok(),
        workspace.list_trash().unwrap().len(),
    );
    let refused = "Err(OutsideWorkspace)".to_string();
    assert_eq!(found, (refused, Some(b"# nota".to_vec()), 0));
}

#[cfg(unix)]
#[test]
fn a_document_outside_the_workspace_is_never_moved() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let (id, file) = with_a_document_led_outside(&env, &workspace);

    let moved = workspace.move_document(id, None);

    let found = (
        format!("{:?}", moved.map(|doc| doc.path.display())),
        fs::read(file).ok(),
    );
    let refused = "Err(OutsideWorkspace)".to_string();
    assert_eq!(found, (refused, Some(b"# nota".to_vec())));
}
