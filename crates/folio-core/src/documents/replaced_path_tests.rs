//! A document that takes the path a missing one still holds in the index.

use uuid::Uuid;

use super::test_docs::write_doc;
use crate::Error;
use crate::indexing::ScanOptions;
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

const LATER: ScanOptions = ScanOptions {
    remove_temp_files: false,
};

fn rel(text: &str) -> RelativePath {
    RelativePath::from_bytes(text).unwrap()
}

fn indexed(workspace: &Workspace, path: &str) -> Uuid {
    let path = write_doc(workspace, path, b"# nota");
    workspace.index_file(&path).unwrap().unwrap().id
}

#[test]
fn a_document_renamed_to_the_path_of_a_trashed_one_keeps_its_identity() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let trashed = indexed(&workspace, "Aula.md");
    let id = indexed(&workspace, "Nota.md");
    workspace.add_favorite_document(id).unwrap();
    workspace.record_opened(id).unwrap();
    workspace.trash_document(trashed).unwrap();

    let renamed = workspace.rename_document(id, "Aula").unwrap();

    assert_eq!((renamed.id, renamed.path), (id, rel("Aula.md")));
    let favorites = workspace.favorites().unwrap();
    let favorites: Vec<_> = favorites.into_iter().map(|f| f.name).collect();
    assert_eq!(favorites, ["Aula.md"]);
    let recents = workspace.recent_documents(10).unwrap();
    let recents: Vec<_> = recents.into_iter().map(|r| r.id).collect();
    assert_eq!(recents, [id]);
}

#[test]
fn a_document_moved_to_the_path_of_a_trashed_one_keeps_its_identity() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let trashed = indexed(&workspace, "Arquivo/Nota.md");
    let id = indexed(&workspace, "Nota.md");
    workspace.add_favorite_document(id).unwrap();
    workspace.record_opened(id).unwrap();
    workspace.trash_document(trashed).unwrap();

    let moved = workspace.move_document(id, Some(&rel("Arquivo"))).unwrap();

    assert_eq!((moved.id, moved.path), (id, rel("Arquivo/Nota.md")));
    let favorites = workspace.favorites().unwrap();
    let favorites: Vec<_> = favorites.into_iter().map(|f| f.name).collect();
    assert_eq!(favorites, ["Nota.md"]);
    let recents = workspace.recent_documents(10).unwrap();
    let recents: Vec<_> = recents.into_iter().map(|r| r.id).collect();
    assert_eq!(recents, [id]);
}

/// Indexed with content of its own, favorited and opened.
fn used(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, path, content);
    let id = workspace.index_file(&path).unwrap().unwrap().id;
    workspace.add_favorite_document(id).unwrap();
    workspace.record_opened(id).unwrap();
    id
}

/// Path and id of everything on disk, of the favorites and of the recents.
type Identities = (Vec<(String, Uuid)>, Vec<String>, Vec<Uuid>);

fn identities(workspace: &Workspace) -> Identities {
    let docs = workspace.documents_inside(None).unwrap().into_iter();
    let docs = docs.map(|doc| (doc.path.display(), doc.id)).collect();
    let favorites = workspace.favorites().unwrap().into_iter();
    let favorites = favorites.map(|f| f.name).collect();
    let recents = workspace.recent_documents(10).unwrap().into_iter();
    let mut recents: Vec<_> = recents.map(|r| r.id).collect();
    recents.sort();
    (docs, favorites, recents)
}

#[test]
fn a_trashed_document_restored_after_losing_its_name_keeps_its_identity() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let trashed = used(&workspace, "Aula.md", b"# aula");
    let other = used(&workspace, "Nota.md", b"# nota maior");
    workspace.trash_document(trashed).unwrap();
    workspace.rename_document(other, "Aula").unwrap();

    let item = workspace
        .list_trash()
        .unwrap()
        .remove(0)
        .id
        .parse()
        .unwrap();
    workspace.restore_from_trash(item, None).unwrap();

    let docs = vec![("Aula (1).md".into(), trashed), ("Aula.md".into(), other)];
    let favorites = vec!["Aula (1).md".into(), "Aula.md".into()];
    let expected = (docs, favorites, vec![trashed, other]);
    assert_eq!(identities(&workspace), expected);
}

#[test]
fn a_moved_document_is_reconnected_after_another_takes_its_old_path() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let moved = used(&workspace, "Aula.md", b"# aula");
    let other = used(&workspace, "Nota.md", b"# nota maior");
    let aside = env.dir("Folio/Outra");
    std::fs::rename(workspace.root().join("Aula.md"), aside.join("Aula.md")).unwrap();
    // Only its old directory is reconciled: the file is not found yet.
    workspace.reconcile_dir(None).unwrap();
    workspace.rename_document(other, "Aula").unwrap();

    let summary = workspace.reconcile_dir(Some(&rel("Outra"))).unwrap();

    assert_eq!((summary.reconnected, summary.added), (1, 0));
    let docs = vec![("Aula.md".into(), other), ("Outra/Aula.md".into(), moved)];
    let favorites = vec!["Aula.md".to_string(), "Aula.md".to_string()];
    assert_eq!(
        identities(&workspace),
        (docs, favorites, vec![moved, other])
    );
}

#[test]
fn a_trashed_folder_restored_after_losing_its_name_keeps_its_documents() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let trashed = used(&workspace, "Aulas/Um.md", b"# um");
    let other = used(&workspace, "Notas/Um.md", b"# nota maior");
    workspace.delete_dir(&rel("Aulas")).unwrap();
    // The folder is already missing from the index; a scan changes nothing.
    workspace.full_scan(LATER, &mut |_| {}).unwrap();
    workspace.rename_dir(&rel("Notas"), "Aulas").unwrap();

    let item = workspace.list_trash().unwrap().remove(0).id;
    workspace
        .restore_from_trash(item.parse().unwrap(), None)
        .unwrap();

    let docs = vec![
        ("Aulas (1)/Um.md".into(), trashed),
        ("Aulas/Um.md".into(), other),
    ];
    let favorites = vec!["Um.md".to_string(), "Um.md".to_string()];
    let expected = (docs, favorites, vec![trashed, other]);
    assert_eq!(identities(&workspace), expected);
}

/// The id of `Aula.md`, trashed, after `Nota.md` took its name.
fn set_aside(workspace: &Workspace) -> Uuid {
    let trashed = used(workspace, "Aula.md", b"# aula");
    let other = used(workspace, "Nota.md", b"# nota maior");
    workspace.trash_document(trashed).unwrap();
    workspace.rename_document(other, "Aula").unwrap();
    trashed
}

#[test]
fn a_path_set_aside_is_one_an_older_folio_reads() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = set_aside(&workspace);

    let sql = "SELECT path FROM documents WHERE id = ?1";
    let raw: Vec<u8> = workspace
        .conn()
        .query_row(sql, [id.to_string()], |row| row.get(0))
        .unwrap();

    let read = RelativePath::from_bytes(raw.clone()).is_ok();
    let raw = String::from_utf8(raw).unwrap();
    assert_eq!((raw, read), (format!(".folio-missing/{id}"), true));
}

#[test]
fn a_document_set_aside_is_not_found_by_its_id() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let aside = set_aside(&workspace);
    // Missing as well, but nothing took its path.
    let missing = indexed(&workspace, "Outra.md");
    workspace.trash_document(missing).unwrap();
    let view = |id| workspace.document_view(id).map(|v| v.document.path);
    let properties = |id| workspace.document_properties(id).map(|p| p.document.path);

    let found = [view(aside), properties(aside)];
    let control = [view(missing), properties(missing)];

    let not_found = |result: &crate::Result<RelativePath>| matches!(result, Err(Error::DocumentNotFound(id)) if *id == aside);
    assert_eq!(found.each_ref().map(not_found), [true, true], "{found:?}");
    // Today: the view opens, and the properties fail to read the file.
    let [viewed, described] = control;
    let viewed = viewed.map_err(|e| e.to_string());
    let described = described.is_err_and(|e| e.is_gone_from_disk());
    assert_eq!((viewed, described), (Ok(rel("Outra.md")), true));
}

#[test]
fn documents_that_left_a_path_unnoticed_keep_their_identity() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let in_folder = used(&workspace, "Aula/Um.md", b"# um");
    let alone = used(&workspace, "Nota.md", b"# nota");
    let folder_comer = used(&workspace, "Outra/Dois.md", b"# dois, maior");
    let file_comer = used(&workspace, "Resumo.md", b"# resumo, bem maior");
    let root = workspace.root();
    // Outside Folio, and no scan sees it before the names are taken again.
    std::fs::rename(root.join("Aula"), root.join("Arquivo")).unwrap();
    std::fs::rename(root.join("Nota.md"), root.join("Antiga.md")).unwrap();

    workspace.rename_dir(&rel("Outra"), "Aula").unwrap();
    workspace.rename_document(file_comer, "Nota").unwrap();
    workspace.full_scan(LATER, &mut |_| {}).unwrap();

    let docs = vec![
        ("Antiga.md".into(), alone),
        ("Arquivo/Um.md".into(), in_folder),
        ("Aula/Dois.md".into(), folder_comer),
        ("Nota.md".into(), file_comer),
    ];
    let (found, favorites, _) = identities(&workspace);
    assert_eq!((found, favorites.len()), (docs, 4));
}

#[test]
fn a_document_is_never_renamed_to_a_name_the_scan_ignores() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "Nota.md");

    let renamed = workspace.rename_document(id, "~$Nota");

    let found = (
        format!("{:?}", renamed.map(|doc| doc.path.display())),
        workspace.root().join("Nota.md").is_file(),
        workspace.document(id).unwrap().path,
    );
    let refused = "Err(InvalidName(Reserved))".to_string();
    assert_eq!(found, (refused, true, rel("Nota.md")));
}
