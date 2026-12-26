//! Listing the library (spec 17, "Metadados sem espera").

use std::collections::BTreeMap;

use rusqlite::Row;

use super::LibraryResult;
use super::document::Entry;
use super::search::search;
use crate::Result;
use crate::documents::index::{COLUMNS, document_row};
use crate::metadata::{FIELDS, FRESH_JOIN, joined};
use crate::recents::read_position;
use crate::workspace::Workspace;

/// What to list. The filters are not part of it yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize, ts_rs::TS)]
#[serde(default, rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryQuery {
    /// Words that must all appear; blank lists everything.
    pub text: String,
    pub scope: LibraryScope,
    /// Name of each language in the interface's own, by primary code (`pt`).
    pub language_names: BTreeMap<String, String>,
}

/// Where the text of a [`LibraryQuery`] is looked for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum LibraryScope {
    /// Title, file name, author and subjects.
    #[default]
    All,
    /// Title and file name.
    Title,
    Author,
    Subject,
    Description,
    Publisher,
    /// The name of the language.
    Language,
}

impl Workspace {
    /// The documents of the workspace, from the database alone: no file is
    /// opened.
    pub fn query_library(&self, query: &LibraryQuery) -> Result<LibraryResult> {
        let sql = format!(
            "SELECT {COLUMNS}, {FIELDS}, {READING} FROM documents {FRESH_JOIN}
             LEFT JOIN recent_documents r ON r.document_id = documents.id
             WHERE missing_since IS NULL
             ORDER BY modified_at DESC, path"
        );
        let conn = self.conn();
        let rows = || -> rusqlite::Result<Vec<Entry>> {
            conn.prepare(&sql)?.query_map([], library_row)?.collect()
        };
        let entries = rows().map_err(|e| self.db_error(e))?;
        drop(conn);
        Ok(LibraryResult {
            documents: search(entries, query),
        })
    }
}

/// What `recent_documents` holds about a document.
const READING: &str = "r.opened_at, r.position, r.position_part, r.position_is_scroll";

fn library_row(row: &Row<'_>) -> rusqlite::Result<Entry> {
    let doc = document_row(row)?;
    let position = read_position(doc.format, row)?;
    let opened_at = row.get("opened_at")?;
    let metadata = joined(row)?;
    Ok(Entry::new(doc, metadata, opened_at, position))
}
