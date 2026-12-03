//! Helpers shared by the Folio trash tests.

use uuid::Uuid;

use crate::documents::test_docs::write_doc;
use crate::workspace::Workspace;

/// A row of the `trash` table, as stored.
#[derive(Debug, PartialEq)]
pub struct Row {
    pub id: String,
    pub original_path: Option<Vec<u8>>,
    pub kind: String,
    pub origin: String,
    pub name: Vec<u8>,
    pub deleted_at: i64,
}

pub fn rows(workspace: &Workspace) -> Vec<Row> {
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

/// Writes a small PDF at `path` and indexes it.
pub fn indexed(workspace: &Workspace, path: &str) -> Uuid {
    let path = write_doc(workspace, path, b"%PDF-1.7\n");
    workspace.index_file(&path).unwrap().unwrap().id
}
