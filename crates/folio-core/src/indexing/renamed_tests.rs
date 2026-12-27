//! A document renamed outside Folio to a name that may or may not be one.

use std::fs;

use crate::documents::test_docs::write_doc;
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

fn listed(workspace: &Workspace) -> Vec<(uuid::Uuid, String)> {
    let docs = workspace.documents_inside(None).unwrap();
    docs.into_iter()
        .map(|doc| (doc.id, doc.path.display()))
        .collect()
}

#[test]
fn a_document_renamed_to_a_name_that_is_not_a_document_is_missing() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    for (path, content) in [
        ("Bak.md", "um"),
        ("Oculta.md", "dois"),
        ("Antes.md", "tres"),
    ] {
        write_doc(&workspace, path, content.as_bytes());
    }
    workspace.reconcile_dir(None).unwrap();
    let kept = listed(&workspace)[0].0;

    let root = workspace.root();
    fs::rename(root.join("Bak.md"), root.join("Bak.md.bak")).unwrap();
    fs::rename(root.join("Oculta.md"), root.join(".Oculta.md")).unwrap();
    fs::rename(root.join("Antes.md"), root.join("Depois.md")).unwrap();
    let summary = workspace.reconcile_dir(None).unwrap();

    assert_eq!(
        (summary.reconnected, summary.missing, listed(&workspace)),
        (1, 2, vec![(kept, "Depois.md".to_string())])
    );
}

#[test]
fn a_document_already_kept_under_a_name_that_is_not_one_is_missing() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    write_doc(&workspace, "Nota.md", b"# nota");
    write_doc(&workspace, "Fica.md", b"# fica");
    workspace.reconcile_dir(None).unwrap();
    let kept = listed(&workspace)[0].0;
    let root = workspace.root();
    fs::rename(root.join("Nota.md"), root.join("Nota.md.bak")).unwrap();
    // What an older Folio did: the index followed the file to that name.
    let sql = "UPDATE documents SET path = CAST('Nota.md.bak' AS BLOB)
               WHERE path = CAST('Nota.md' AS BLOB)";
    assert_eq!(workspace.conn().execute(sql, []).unwrap(), 1);

    let summary = workspace.reconcile_dir(None).unwrap();

    assert_eq!(
        (summary.missing, listed(&workspace)),
        (1, vec![(kept, "Fica.md".to_string())])
    );
}
