//! The Folio trash (spec 11): deleted items live in `.folio/trash/<id>/`
//! inside the workspace, where the Folio lists, restores and purges them.

mod send;

pub(crate) use send::Entry;

/// What a trashed item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Document,
    Dir,
}

impl Kind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Dir => "dir",
        }
    }
}

/// Where a trashed item came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origin {
    Workspace,
    Inbox,
}

impl Origin {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Inbox => "inbox",
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use uuid::Uuid;

    use crate::documents::test_docs::write_doc;
    use crate::paths::RelativePath;
    use crate::workspace::Workspace;
    use crate::workspace::test_env::TestEnv;

    /// A row of the `trash` table, as stored.
    #[derive(Debug, PartialEq)]
    struct Row {
        id: String,
        original_path: Option<Vec<u8>>,
        kind: String,
        origin: String,
        name: Vec<u8>,
        deleted_at: i64,
    }

    fn rows(workspace: &Workspace) -> Vec<Row> {
        let conn = workspace.conn();
        let mut stmt = conn
            .prepare("SELECT id, original_path, kind, origin, name, deleted_at FROM trash")
            .unwrap();
        stmt.query_map([], |row| {
            Ok(Row {
                id: row.get(0)?,
                original_path: row.get(1)?,
                kind: row.get(2)?,
                origin: row.get(3)?,
                name: row.get(4)?,
                deleted_at: row.get(5)?,
            })
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    }

    fn indexed(workspace: &Workspace, path: &str) -> Uuid {
        let path = write_doc(workspace, path, b"%PDF-1.7\n");
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn trash_document_moves_file_into_folio_trash() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");

        workspace.trash_document(doc).unwrap();

        let id = &rows(&workspace)[0].id;
        let kept = workspace
            .root()
            .join(".folio/trash")
            .join(id)
            .join("Trabalho.pdf");
        assert_eq!(fs::read(kept).unwrap(), b"%PDF-1.7\n");
        assert!(!workspace.root().join("Faculdade/Trabalho.pdf").exists());
    }

    #[test]
    fn trash_document_records_where_it_came_from_and_when() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        env.clock.set(5_000);

        workspace.trash_document(doc).unwrap();

        let [row] = rows(&workspace).try_into().unwrap();
        let from = row.original_path.as_deref();
        assert_eq!(from, Some(&b"Faculdade/Trabalho.pdf"[..]));
        let facts = (row.kind.as_str(), row.origin.as_str(), row.deleted_at);
        assert_eq!(facts, ("document", "workspace", 5_000));
        assert_eq!(row.name, b"Trabalho.pdf");
    }

    #[test]
    fn trashed_document_leaves_interface_and_is_missing_in_index() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        env.clock.set(7_000);

        workspace.trash_document(doc).unwrap();

        let folder = RelativePath::from_bytes("Faculdade").unwrap();
        assert!(workspace.list_documents(Some(&folder)).unwrap().is_empty());
        let missing: Option<i64> = workspace
            .conn()
            .query_row(
                "SELECT missing_since FROM documents WHERE id = ?1",
                [doc.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(missing, Some(7_000));
    }

    #[test]
    fn trash_dir_moves_whole_folder_into_folio_trash() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Faculdade/TCC/nota.txt", b"anotacao");

        workspace
            .delete_dir(&RelativePath::from_bytes("Faculdade").unwrap())
            .unwrap();

        let [row] = rows(&workspace).try_into().unwrap();
        let kept = workspace.root().join(".folio/trash").join(&row.id);
        assert_eq!(
            fs::read(kept.join("Faculdade/TCC/nota.txt")).unwrap(),
            b"anotacao"
        );
        assert!(!workspace.root().join("Faculdade").exists());
        assert_eq!(
            (row.kind, row.original_path),
            ("dir".to_string(), Some(b"Faculdade".to_vec()))
        );
    }
}
