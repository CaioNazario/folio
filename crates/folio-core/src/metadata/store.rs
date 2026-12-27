//! The `document_metadata` table (spec 04): one row per document, valid
//! while the file keeps the size and mtime it had when extracted, and the
//! extraction that read it is the current one.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::{Map, Value, json};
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
    Ok(stored(conn, id, facts)?.and_then(of_current_extraction))
}

/// The row of `id` for the file as `facts` say, whatever it holds.
fn stored(conn: &Connection, id: Uuid, facts: &FileFacts) -> rusqlite::Result<Option<Metadata>> {
    let stamp = (id.to_string(), facts.size as i64, facts.modified_at);
    conn.query_row(LOAD, stamp, metadata_row).optional()
}

/// `metadata` without its version mark; `None` when an older extraction
/// stored it.
fn of_current_extraction(mut metadata: Metadata) -> Option<Metadata> {
    let version = metadata.extra.remove(EXTRACTION_KEY)?.as_u64()?;
    (version >= EXTRACTION).then_some(metadata)
}

/// Marks, in `extra`, the row of a file whose content could not be read. It
/// holds the extraction that failed, under another name than [`EXTRACTION_KEY`],
/// so the row never counts as metadata.
const FAILED_KEY: &str = "folio:failed";

/// Counts, in `extra`, the readings of the file that began and never ended: the
/// process went down, or the app was closed, while they ran. It holds the
/// `count` and the `extraction` that made them.
const ATTEMPTS_KEY: &str = "folio:attempts";

/// The unfinished readings after which the background queue gives a file up.
const MAX_INTERRUPTED: u64 = 2;

/// Whether the file of a row of [`FRESH_JOIN`] is still to be read: it has no
/// current metadata, did not fail and was not given up, as it is.
pub fn unread(row: &Row<'_>) -> rusqlite::Result<bool> {
    let first = row.as_ref().column_index("title")?;
    let metadata = metadata_at(row, first)?;
    let failed = is_current(metadata.extra.get(FAILED_KEY));
    let given_up = attempts(&metadata) >= MAX_INTERRUPTED;
    Ok(!failed && !given_up && of_current_extraction(metadata).is_none())
}

/// Whether the version a mark holds is the current extraction: a newer one may
/// read what an older one could not.
fn is_current(version: Option<&Value>) -> bool {
    version
        .and_then(Value::as_u64)
        .is_some_and(|version| version >= EXTRACTION)
}

/// The unfinished readings by the current extraction.
fn attempts(metadata: &Metadata) -> u64 {
    let mark = metadata.extra.get(ATTEMPTS_KEY);
    let mark = mark.filter(|mark| is_current(mark.get("extraction")));
    let count = mark.and_then(|mark| mark.get("count")?.as_u64());
    count.unwrap_or(0)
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
    write(conn, id, facts, metadata, &extra)
}

/// Remembers that the file of `id`, as `facts` say, could not be read.
pub fn save_failure(conn: &Connection, id: Uuid, facts: &FileFacts) -> rusqlite::Result<()> {
    let extra = Map::from_iter([(FAILED_KEY.to_string(), EXTRACTION.into())]);
    write(conn, id, facts, &Metadata::default(), &extra)
}

/// Remembers that a reading of the file of `id` begins, unless its metadata
/// is already current. What the reading saves replaces this row.
pub fn save_attempt(conn: &Connection, id: Uuid, facts: &FileFacts) -> rusqlite::Result<()> {
    let row = stored(conn, id, facts)?;
    let count = row.as_ref().map_or(0, attempts) + 1;
    if row.and_then(of_current_extraction).is_some() {
        return Ok(());
    }
    let mark = json!({ "extraction": EXTRACTION, "count": count });
    let extra = Map::from_iter([(ATTEMPTS_KEY.to_string(), mark)]);
    write(conn, id, facts, &Metadata::default(), &extra)
}

/// Drops the row of [`save_attempt`] of a reading that ended without saying
/// anything about the content of the file.
pub fn forget_attempt(conn: &Connection, id: Uuid) -> rusqlite::Result<()> {
    conn.execute(FORGET_ATTEMPT, [id.to_string()])?;
    Ok(())
}

const FORGET_ATTEMPT: &str = "DELETE FROM document_metadata
     WHERE document_id = ?1 AND json_extract(extra, '$.\"folio:attempts\"') IS NOT NULL";

fn write(
    conn: &Connection,
    id: Uuid,
    facts: &FileFacts,
    metadata: &Metadata,
    extra: &Map<String, Value>,
) -> rusqlite::Result<()> {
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
            to_json(extra),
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
