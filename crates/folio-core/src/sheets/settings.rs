//! The `sheet_settings` table (spec 12, "Cabeçalho"): what the user chose
//! for each sheet of a spreadsheet.

use rusqlite::OptionalExtension;
use uuid::Uuid;

use crate::Result;
use crate::workspace::Workspace;

impl Workspace {
    /// Whether the user said the first row of sheet `sheet` of `id` is a
    /// header, if they did.
    pub(crate) fn sheet_header_choice(&self, id: Uuid, sheet: u32) -> Result<Option<bool>> {
        self.read_conn()
            .query_row(LOAD, (id.to_string(), sheet), |row| row.get(0))
            .optional()
            .map_err(|e| self.db_error(e))
    }

    /// Keeps the user's choice about the header of sheet `sheet` of `id`.
    pub(crate) fn save_sheet_header(&self, id: Uuid, sheet: u32, has_header: bool) -> Result<()> {
        self.conn()
            .execute(SAVE, (id.to_string(), sheet, has_header))
            .map(drop)
            .map_err(|e| self.db_error(e))
    }
}

const LOAD: &str = "SELECT has_header FROM sheet_settings WHERE document_id = ?1 AND sheet = ?2";

const SAVE: &str = "INSERT OR REPLACE INTO sheet_settings (document_id, sheet, has_header)
     VALUES (?1, ?2, ?3)";

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use crate::documents::test_docs::write_doc;
    use crate::sheets::test_books::{sheet, xlsx};
    use crate::workspace::Workspace;
    use crate::workspace::test_env::TestEnv;

    fn spreadsheet(workspace: &Workspace) -> Uuid {
        let bytes = xlsx(&[sheet("A", ""), sheet("B", "")]);
        let path = write_doc(workspace, "Notas.xlsx", &bytes);
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn header_choice_is_saved_per_sheet() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = spreadsheet(&workspace);

        workspace.save_sheet_header(id, 1, true).unwrap();
        workspace.save_sheet_header(id, 2, false).unwrap();

        let choices = [1, 2, 3].map(|sheet| workspace.sheet_header_choice(id, sheet).unwrap());
        assert_eq!(choices, [Some(true), Some(false), None]);
    }

    #[test]
    fn deleting_a_document_deletes_its_sheet_settings() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = spreadsheet(&workspace);
        workspace.save_sheet_header(id, 2, true).unwrap();

        workspace
            .conn()
            .execute("DELETE FROM documents WHERE id = ?1", [id.to_string()])
            .unwrap();

        let rows: i64 = workspace
            .conn()
            .query_row("SELECT COUNT(*) FROM sheet_settings", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }
}
