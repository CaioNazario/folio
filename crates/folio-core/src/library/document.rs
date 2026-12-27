//! A document as the library shows it (spec 17, "O documento da biblioteca").

use std::borrow::Borrow;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::Path;

use serde_json::{Map, Value};
use uuid::Uuid;

use super::FilterCounts;
use crate::documents::{Document, Format};
use crate::metadata::section;
use crate::model::Metadata;
use crate::paths::RelativePath;
use crate::recents::{ReadingPosition, progress, project_name};

/// The index entry of a document with its cached metadata and reading state.
#[derive(Debug, Clone, PartialEq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryDocument {
    pub id: Uuid,
    pub path: RelativePath,
    /// File name; invalid UTF-8 bytes show as U+FFFD.
    pub name: String,
    pub format: Format,
    pub valid: bool,
    pub protected: bool,
    pub size: u64,
    /// Filesystem mtime, in ms UTC.
    pub modified_at: i64,
    /// The title of the metadata, or the file name without the extension.
    pub title: String,
    /// First level 2 heading of a Markdown body.
    pub section: Option<String>,
    pub author: Option<String>,
    /// Subject and keywords, without blanks or repeats.
    pub subjects: Vec<String>,
    /// As the file declares it.
    pub language: Option<String>,
    /// Creation (or publication) declared by the document, in ms UTC.
    pub document_date: Option<i64>,
    /// Name of the project it is in; `None` at the root.
    pub project: Option<String>,
    /// When it was last opened, if it is among the recents, in ms UTC.
    pub opened_at: Option<i64>,
    /// From 0 to 1; `None` when unknown.
    pub progress: Option<f64>,
}

/// A listed document with what is searched but never sent to the interface.
pub(super) struct Entry {
    pub document: LibraryDocument,
    pub description: Vec<String>,
    pub publisher: Option<String>,
}

impl Entry {
    pub(super) fn new(
        doc: Document,
        metadata: Option<Metadata>,
        opened_at: Option<i64>,
        position: Option<ReadingPosition>,
    ) -> Self {
        // An older row of an invalid or protected document never shows.
        let metadata = metadata.filter(|_| doc.valid && !doc.protected);
        let extra = metadata.as_ref().map(|m| &m.extra);
        let description = extra.map_or_else(Vec::new, |extra| descriptions(doc.format, extra));
        let publisher = extra.and_then(|extra| text(extra, "publisher"));
        Self {
            document: LibraryDocument::new(doc, metadata, opened_at, position),
            description,
            publisher,
        }
    }
}

/// An entry as the filters take it: their own, or one of the list the
/// workspace keeps, of which only what is answered gets copied.
pub(super) trait Listed {
    type Document: Borrow<LibraryDocument> + Into<LibraryDocument>;
    fn entry(&self) -> &Entry;
    fn into_document(self) -> Self::Document;
}

impl Listed for Entry {
    type Document = LibraryDocument;

    fn entry(&self) -> &Entry {
        self
    }

    fn into_document(self) -> LibraryDocument {
        self.document
    }
}

impl<'a> Listed for &'a Entry {
    type Document = &'a LibraryDocument;

    fn entry(&self) -> &Entry {
        self
    }

    fn into_document(self) -> &'a LibraryDocument {
        &self.document
    }
}

impl From<&LibraryDocument> for LibraryDocument {
    fn from(document: &LibraryDocument) -> Self {
        document.clone()
    }
}

/// The description, and the comments of the formats that keep it there.
fn descriptions(format: Format, extra: &Map<String, Value>) -> Vec<String> {
    let in_comments = matches!(
        format,
        Format::Docx | Format::Xlsx | Format::Odt | Format::Ods
    );
    let keys = [Some("description"), in_comments.then_some("comments")];
    let keys = keys.into_iter().flatten();
    keys.filter_map(|key| text(extra, key)).collect()
}

/// The answer of [`Workspace::query_library`].
///
/// [`Workspace::query_library`]: crate::workspace::Workspace::query_library
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryResult {
    /// From the newest change to the oldest.
    pub documents: Vec<LibraryDocument>,
    pub counts: FilterCounts,
}

impl LibraryDocument {
    /// `doc` with what its cached metadata, if any, and its reading state
    /// add to it.
    pub(super) fn new(
        doc: Document,
        metadata: Option<Metadata>,
        opened_at: Option<i64>,
        position: Option<ReadingPosition>,
    ) -> Self {
        Self {
            opened_at,
            progress: progress(position, metadata.as_ref()),
            ..Self::indexed(doc).described(metadata.unwrap_or_default())
        }
    }

    /// What the index alone says.
    fn indexed(doc: Document) -> Self {
        Self {
            project: project_name(&doc.path),
            id: doc.id,
            path: doc.path,
            name: doc.name,
            format: doc.format,
            valid: doc.valid,
            protected: doc.protected,
            size: doc.size,
            modified_at: doc.modified_at,
            title: String::new(),
            section: None,
            author: None,
            subjects: Vec::new(),
            language: None,
            document_date: None,
            opened_at: None,
            progress: None,
        }
    }

    fn described(self, metadata: Metadata) -> Self {
        Self {
            title: title(metadata.title, &self.name),
            section: section(&metadata.extra),
            author: trimmed(metadata.author),
            subjects: subjects(metadata.subject, metadata.keywords),
            language: trimmed(text(&metadata.extra, "language")),
            document_date: metadata.created_at,
            ..self
        }
    }
}

fn text(extra: &Map<String, Value>, key: &str) -> Option<String> {
    extra.get(key)?.as_str().map(str::to_string)
}

/// Subject then keywords, trimmed, without blanks or case-only repeats.
fn subjects(subject: Option<String>, keywords: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let values = subject.into_iter().chain(keywords);
    values
        .filter_map(|value| trimmed(Some(value)))
        .filter(|value| seen.insert(value.to_lowercase()))
        .collect()
}

/// The declared title, trimmed, or `name` without its extension.
fn title(declared: Option<String>, name: &str) -> String {
    trimmed(declared).unwrap_or_else(|| stem(name))
}

/// `value` without the surrounding spaces; `None` when nothing is left.
fn trimmed(value: Option<String>) -> Option<String> {
    let value = value?.trim().to_string();
    Some(value).filter(|value| !value.is_empty())
}

fn stem(name: &str) -> String {
    let stem = Path::new(name).file_stem().unwrap_or(OsStr::new(name));
    stem.to_string_lossy().into_owned()
}
