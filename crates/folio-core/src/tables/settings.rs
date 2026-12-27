//! The `table_settings` table (spec 12, "Cabeçalho"): what the user chose
//! for a table, kept per document.

use rusqlite::OptionalExtension;
use uuid::Uuid;

use crate::Result;
use crate::workspace::Workspace;

impl Workspace {
    /// Whether the user said the first row of `id` is a header, if they did.
    pub(crate) fn table_header_choice(&self, id: Uuid) -> Result<Option<bool>> {
        self.read_conn()
            .query_row(LOAD, [id.to_string()], |row| row.get(0))
            .optional()
            .map_err(|e| self.db_error(e))
    }

    /// Keeps the user's choice about the header of `id`.
    pub(crate) fn save_table_header(&self, id: Uuid, has_header: bool) -> Result<()> {
        self.conn()
            .execute(SAVE, (id.to_string(), has_header))
            .map(drop)
            .map_err(|e| self.db_error(e))
    }
}

const LOAD: &str = "SELECT has_header FROM table_settings WHERE document_id = ?1";

const SAVE: &str = "INSERT OR REPLACE INTO table_settings (document_id, has_header)
     VALUES (?1, ?2)";

#[cfg(test)]
mod tests {
    use crate::documents::test_docs::write_doc;
    use crate::workspace::test_env::TestEnv;
    use uuid::Uuid;

    fn csv(workspace: &crate::workspace::Workspace) -> Uuid {
        let path = write_doc(workspace, "Dados.csv", b"a,b\n1,2\n");
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn deleting_a_document_deletes_its_table_settings() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = csv(&workspace);
        workspace.save_table_header(id, true).unwrap();

        workspace
            .conn()
            .execute("DELETE FROM documents WHERE id = ?1", [id.to_string()])
            .unwrap();

        let rows: i64 = workspace
            .conn()
            .query_row("SELECT COUNT(*) FROM table_settings", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }
}
