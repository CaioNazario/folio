//! The format metadata of a document, cached in `document_metadata` (spec 04)
//! and extracted by the readers (spec 07, "Metadados").

mod marks;
mod store;
#[cfg(test)]
pub(crate) use marks::paged_metadata;
pub(crate) use marks::{has_estimated_pages, section};
pub(crate) use store::{FIELDS, FRESH_JOIN, joined, unread};

#[cfg(test)]
mod image_tests;

use std::fs::File;
use std::path::Path;

use uuid::Uuid;

use crate::documents::file_facts::FileFacts;
use crate::documents::{Document, Format};
use crate::epub::read_epub_metadata;
use crate::images::image_metadata;
use crate::model::Metadata;
use crate::readers::{
    ReadError, check_inflated, read_docx_paged_metadata, read_odt_paged_metadata,
    read_pdf_metadata, read_rtf_metadata,
};
use crate::sheets::read_sheet_metadata;
use crate::size_limit::{MAX_DOCUMENT_BYTES, read_capped};
use crate::tables::{TableLimits, table_metadata};
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// What the document `id` says about itself, from the cache while the
    /// file is unchanged. `None` when it is password protected: its content
    /// never reaches the index.
    pub fn document_metadata(&self, id: Uuid) -> Result<Option<Metadata>> {
        let doc = self.document(id)?;
        if !doc.valid {
            return Err(Error::InvalidDocument(id.into()));
        }
        if doc.protected {
            return Ok(None);
        }
        if !has_extractor(doc.format) {
            return Ok(Some(Metadata::default()));
        }
        self.cached_metadata(&doc).map(Some)
    }

    /// Keeps the number of rows of a table in its cached metadata, as long
    /// as the file is as `facts` say.
    pub(crate) fn record_table_rows(&self, id: Uuid, facts: &FileFacts, rows: u32) -> Result<()> {
        let Some(mut metadata) = self.document_metadata(id)? else {
            return Ok(());
        };
        metadata.extra.insert("rows".to_string(), rows.into());
        let conn = self.conn();
        store::save(&conn, id, facts, &metadata).map_err(|e| self.db_error(e))
    }

    /// Remembers that the file of the document `id`, as `facts` say, could
    /// not be read, so the background queue leaves it until it changes.
    pub(crate) fn record_unreadable(&self, id: Uuid, facts: &FileFacts) -> Result<()> {
        store::save_failure(&self.conn(), id, facts).map_err(|e| self.db_error(e))
    }

    /// Remembers that the background queue begins reading the document `id`,
    /// so a file that takes the process down is not read for ever.
    pub(crate) fn record_attempt(&self, id: Uuid, facts: &FileFacts) -> Result<()> {
        store::save_attempt(&self.conn(), id, facts).map_err(|e| self.db_error(e))
    }

    /// Takes back [`Self::record_attempt`].
    pub(crate) fn forget_attempt(&self, id: Uuid) -> Result<()> {
        store::forget_attempt(&self.conn(), id).map_err(|e| self.db_error(e))
    }

    /// The metadata of `doc` from the cache, extracted again when its file
    /// changed since.
    fn cached_metadata(&self, doc: &Document) -> Result<Metadata> {
        let full = doc.path.resolve(self.root());
        let facts = FileFacts::read(&full)?;
        let cached = store::load(&self.conn(), doc.id, &facts).map_err(|e| self.db_error(e))?;
        if let Some(cached) = cached {
            return Ok(cached);
        }
        let metadata = read_metadata(&full, doc.format, doc.id, MAX_DOCUMENT_BYTES)?;
        self.keep_extraction(doc.id, &facts, metadata)
    }

    /// Caches what was just extracted from the file of `id`, and returns what
    /// the cache holds now.
    /// The rows of a table are counted apart, maybe while the file was being
    /// extracted: those already in the cache stay.
    fn keep_extraction(
        &self,
        id: Uuid,
        facts: &FileFacts,
        mut metadata: Metadata,
    ) -> Result<Metadata> {
        let conn = self.conn();
        let cached = store::load(&conn, id, facts).map_err(|e| self.db_error(e))?;
        if let Some(rows) = cached.and_then(|mut cached| cached.extra.remove("rows")) {
            metadata.extra.insert("rows".to_string(), rows);
        }
        store::save(&conn, id, facts, &metadata).map_err(|e| self.db_error(e))?;
        Ok(metadata)
    }
}

/// Whether Folio extracts metadata from `format`. The others always have
/// empty metadata, never cached: when one of them gains an extractor, no
/// stale empty entry hides what it extracts.
pub(crate) fn has_extractor(format: Format) -> bool {
    !matches!(format, Format::Txt)
}

/// The metadata of the file at `path`, read whole only up to `limit` bytes:
/// above it they are empty, since reading it is what the limit refuses
/// (spec 04, "Arquivo acima do limite").
fn read_metadata(path: &Path, format: Format, id: Uuid, limit: u64) -> Result<Metadata> {
    if let Some(metadata) = read_by_path(path, format) {
        return metadata;
    }
    let file = File::open(path).map_err(|e| Error::io(path, e))?;
    let bytes = match read_capped(file, path, limit) {
        Err(Error::TooLarge { .. }) => return Ok(Metadata::default()),
        other => other?,
    };
    if matches!(
        format,
        Format::Docx | Format::Xlsx | Format::Ods | Format::Odt | Format::Epub
    ) {
        check_inflated(&bytes, limit).map_err(|e| Error::read(id, e))?;
    }
    extract(format, &bytes).map_err(|e| Error::read(id, e))
}

/// The metadata of an image or a table, read from the start of the file by
/// path, so the size limit does not apply; `None` for the other formats.
fn read_by_path(path: &Path, format: Format) -> Option<Result<Metadata>> {
    match format {
        Format::Jpeg | Format::Png => {
            Some(image_metadata(path, format).map_err(|e| Error::io(path, e)))
        }
        Format::Csv => {
            let tsv = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("tsv"));
            Some(table_metadata(path, tsv, TableLimits::default()).map_err(|e| Error::io(path, e)))
        }
        _ => None,
    }
}

/// The metadata of a file in `format`, read from its `bytes`.
fn extract(format: Format, bytes: &[u8]) -> std::result::Result<Metadata, ReadError> {
    match format {
        Format::Docx => read_docx_paged_metadata(bytes).map(marks::paged_metadata),
        Format::Pdf => read_pdf_metadata(bytes),
        Format::Md => Ok(marks::md_metadata(bytes)),
        Format::Xlsx | Format::Ods => read_sheet_metadata(bytes, format),
        Format::Epub => read_epub_metadata(bytes),
        Format::Rtf => read_rtf_metadata(bytes),
        Format::Odt => read_odt_paged_metadata(bytes).map(marks::paged_metadata),
        Format::Txt | Format::Csv | Format::Jpeg | Format::Png => Ok(Metadata::default()),
    }
}

#[cfg(test)]
mod tests;
