//! The `document_metadata` table (spec 04): one row per document, valid
//! while the file keeps the size and mtime it had when extracted, and the
//! extraction that read it is the current one.

use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::documents::file_facts::FileFacts;
use crate::model::Metadata;

/// The version of what the readers extract. Raise it when they start to
/// extract something new, so the cached rows are read again.
const EXTRACTION: u64 = 2;

/// Where `extra` keeps [`EXTRACTION`]; only this module sees it.
const EXTRACTION_KEY: &str = "folio:extraction";

/// The cached metadata of `id`, when it was extracted from the file as it is
/// now (`facts`) by the current extraction.
pub fn load(conn: &Connection, id: Uuid, facts: &FileFacts) -> rusqlite::Result<Option<Metadata>> {
    let stamp = (id.to_string(), facts.size as i64, facts.modified_at);
    let row = conn.query_row(LOAD, stamp, metadata_row).optional()?;
    Ok(row.and_then(of_current_extraction))
}

/// `metadata` without its version mark; `None` when an older extraction
/// stored it.
fn of_current_extraction(mut metadata: Metadata) -> Option<Metadata> {
    let version = metadata.extra.remove(EXTRACTION_KEY)?.as_u64()?;
    (version >= EXTRACTION).then_some(metadata)
}

/// The columns [`metadata_at`] reads, in its order.
macro_rules! fields {
    () => {
        "title, author, subject, keywords, doc_created_at, doc_modified_at, pages, extra"
    };
}

pub const FIELDS: &str = fields!();

const LOAD: &str = concat!(
    "SELECT ",
    fields!(),
    " FROM document_metadata
     WHERE document_id = ?1 AND extracted_size = ?2 AND extracted_modified_at = ?3"
);

/// [`load`]'s freshness rule for a listing of `documents`, against the size
/// and mtime the index holds. Select [`FIELDS`] and read them with
/// [`joined`].
pub const FRESH_JOIN: &str = "LEFT JOIN document_metadata m ON m.document_id = documents.id
     AND m.extracted_size = documents.size
     AND m.extracted_modified_at = documents.modified_at";

/// The metadata of a row of [`FRESH_JOIN`]; `None` without a current one.
pub fn joined(row: &Row<'_>) -> rusqlite::Result<Option<Metadata>> {
    let first = row.as_ref().column_index("title")?;
    Ok(of_current_extraction(metadata_at(row, first)?))
}

fn metadata_row(row: &Row<'_>) -> rusqlite::Result<Metadata> {
    metadata_at(row, 0)
}

fn metadata_at(row: &Row<'_>, first: usize) -> rusqlite::Result<Metadata> {
    Ok(Metadata {
        title: row.get(first)?,
        author: row.get(first + 1)?,
        subject: row.get(first + 2)?,
        keywords: from_json(row.get(first + 3)?),
        created_at: row.get(first + 4)?,
        modified_at: row.get(first + 5)?,
        pages: row.get(first + 6)?,
        extra: from_json(row.get(first + 7)?),
    })
}

/// Replaces the cached metadata of `id`, stamped with the file it came from.
pub fn save(
    conn: &Connection,
    id: Uuid,
    facts: &FileFacts,
    metadata: &Metadata,
) -> rusqlite::Result<()> {
    let mut extra = metadata.extra.clone();
    extra.insert(EXTRACTION_KEY.to_string(), EXTRACTION.into());
    conn.execute(
        SAVE,
        params![
            id.to_string(),
            metadata.title,
            metadata.author,
            metadata.subject,
            to_json(&metadata.keywords),
            metadata.created_at,
            metadata.modified_at,
            metadata.pages,
            to_json(&extra),
            facts.size as i64,
            facts.modified_at,
        ],
    )?;
    Ok(())
}

const SAVE: &str = "INSERT OR REPLACE INTO document_metadata (document_id, title, author,
     subject, keywords, doc_created_at, doc_modified_at, pages, extra, extracted_size,
     extracted_modified_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)";

/// Serializing strings and JSON values cannot fail.
fn to_json(value: &impl serde::Serialize) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// The cache is rebuilt from the files, so an unreadable column is empty.
fn from_json<T: serde::de::DeserializeOwned + Default>(text: Option<String>) -> T {
    text.and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}
