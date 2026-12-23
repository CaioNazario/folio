//! Everything the library shows and filters about each document: the index,
//! the cached metadata and the reading state.

use std::collections::HashSet;
use std::panic::{self, AssertUnwindSafe};

use uuid::Uuid;

use crate::Result;
use crate::documents::{Document, Format};
use crate::model::Metadata;
use crate::paths::RelativePath;
use crate::recents::{ReadingPosition, ReadingStates, project_name};
use crate::workspace::Workspace;

#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryDocument {
    pub id: Uuid,
    pub path: RelativePath,
    /// File name for the UI.
    pub name: String,
    /// The title the document declares; else the name without its extension.
    pub title: String,
    pub author: Option<String>,
    pub subjects: Vec<String>,
    /// The language code as the document declares it, such as `pt-BR`.
    pub language: Option<String>,
    pub format: Format,
    pub valid: bool,
    pub protected: bool,
    /// The project, when the document is inside one.
    pub project: Option<String>,
    pub size: u64,
    /// Filesystem mtime, in ms since the Unix epoch.
    pub modified_at: i64,
    /// Creation date the document declares, in ms since the Unix epoch.
    pub document_date: Option<i64>,
    pub opened_at: Option<i64>,
    /// How much was read, from 0 to 1; `None` without a reliable total.
    pub progress: Option<f64>,
}

impl Workspace {
    /// Every document present on disk, the latest modified first.
    pub fn list_library(&self) -> Result<Vec<LibraryDocument>> {
        let mut documents = self.documents_inside(None)?;
        documents.sort_by_key(|doc| std::cmp::Reverse(doc.modified_at));
        let states = self.reading_states()?;
        Ok(documents
            .into_iter()
            .map(|doc| self.library_document(doc, &states))
            .collect())
    }

    fn library_document(&self, doc: Document, states: &ReadingStates) -> LibraryDocument {
        let metadata = self.metadata_or_empty(doc.id);
        let state = states.get(&doc.id).copied();
        LibraryDocument {
            title: title_of(&metadata, &doc.name),
            subjects: subjects_of(&metadata),
            language: language_of(&metadata),
            progress: state.and_then(|s| progress_of(s.1?, &metadata)),
            opened_at: state.map(|s| s.0),
            project: project_name(&doc.path),
            author: metadata.author,
            document_date: metadata.created_at,
            id: doc.id,
            path: doc.path,
            name: doc.name,
            format: doc.format,
            valid: doc.valid,
            protected: doc.protected,
            size: doc.size,
            modified_at: doc.modified_at,
        }
    }

    /// The metadata of `id`; empty when protected, invalid or unreadable. A
    /// reader that panics on a bad file must not take the listing with it.
    fn metadata_or_empty(&self, id: Uuid) -> Metadata {
        let read = panic::catch_unwind(AssertUnwindSafe(|| self.document_metadata(id)));
        read.ok().and_then(Result::ok).flatten().unwrap_or_default()
    }
}

pub(crate) fn title_of(metadata: &Metadata, name: &str) -> String {
    let declared = metadata.title.as_deref().map(str::trim);
    if let Some(title) = declared.filter(|title| !title.is_empty()) {
        return title.to_string();
    }
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    stem.to_string()
}

/// The subject and the keywords, trimmed, without blanks or repeats
/// (ignoring case).
pub(crate) fn subjects_of(metadata: &Metadata) -> Vec<String> {
    let mut seen = HashSet::new();
    metadata
        .subject
        .iter()
        .chain(&metadata.keywords)
        .map(|text| text.trim())
        .filter(|text| !text.is_empty() && seen.insert(text.to_lowercase()))
        .map(str::to_string)
        .collect()
}

fn language_of(metadata: &Metadata) -> Option<String> {
    let code = metadata.extra.get("language")?.as_str()?.trim();
    (!code.is_empty()).then(|| code.to_string())
}

/// Sheets and rows have no total known without reading the whole file.
fn progress_of(position: ReadingPosition, metadata: &Metadata) -> Option<f64> {
    match position {
        ReadingPosition::Scroll { fraction } => Some(fraction),
        // Pages counted by the Folio are not the ones the reader pages by.
        ReadingPosition::Page { .. } if metadata.pages_estimated == Some(true) => None,
        ReadingPosition::Page { page } => ratio(f64::from(page), metadata.pages?),
        ReadingPosition::Chapter { chapter, fraction } => {
            let total = metadata.extra.get("chapters")?.as_u64()?;
            let read = f64::from(chapter.saturating_sub(1)) + fraction;
            ratio(read, u32::try_from(total).ok()?)
        }
        ReadingPosition::Row { .. } | ReadingPosition::Sheet { .. } => None,
    }
}

/// `read` of `total`; `None` when the total is zero or already passed, which
/// means it is not the one the reader pages by.
fn ratio(read: f64, total: u32) -> Option<f64> {
    let total = f64::from(total);
    (total > 0.0 && read <= total).then(|| read / total)
}
