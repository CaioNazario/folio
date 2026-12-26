//! Listing the library (spec 17, "Metadados sem espera").

use rusqlite::Row;

use super::{LibraryDocument, LibraryResult};
use crate::Result;
use crate::documents::index::{COLUMNS, document_row};
use crate::metadata::{FIELDS, FRESH_JOIN, joined};
use crate::recents::read_position;
use crate::workspace::Workspace;

/// What to list. The text and the filters are not part of it yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct LibraryQuery {}

impl Workspace {
    /// The documents of the workspace, from the database alone: no file is
    /// opened.
    pub fn query_library(&self, _query: &LibraryQuery) -> Result<LibraryResult> {
        let sql = format!(
            "SELECT {COLUMNS}, {FIELDS}, {READING} FROM documents {FRESH_JOIN}
             LEFT JOIN recent_documents r ON r.document_id = documents.id
             WHERE missing_since IS NULL
             ORDER BY modified_at DESC, path"
        );
        let conn = self.conn();
        let query = || -> rusqlite::Result<Vec<LibraryDocument>> {
            conn.prepare(&sql)?.query_map([], library_row)?.collect()
        };
        let documents = query().map_err(|e| self.db_error(e))?;
        Ok(LibraryResult { documents })
    }
}

/// What `recent_documents` holds about a document.
const READING: &str = "r.opened_at, r.position, r.position_part, r.position_is_scroll";

fn library_row(row: &Row<'_>) -> rusqlite::Result<LibraryDocument> {
    let doc = document_row(row)?;
    let position = read_position(doc.format, row)?;
    let opened_at = row.get("opened_at")?;
    let metadata = joined(row)?;
    Ok(LibraryDocument::new(doc, metadata, opened_at, position))
}
