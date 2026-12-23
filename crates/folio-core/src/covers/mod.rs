//! Document covers: a small JPEG for the documents that have a natural image
//! (EPUB cover, first page of a PDF, the JPEG or PNG itself).

mod cache;
mod image;

use std::fs::File;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use hayro::RenderCache;
use hayro::hayro_interpret::InterpreterSettings;
use uuid::Uuid;

use crate::conversion::render_page;
use crate::documents::file_facts::FileFacts;
use crate::documents::{Document, Format};
use crate::epub::cover_image;
use crate::readers::open_pdf_owned;
use crate::size_limit::{MAX_DOCUMENT_BYTES, read_capped};
use crate::workspace::Workspace;
use crate::{Error, Result};

/// The widest a cover is; a narrower source is not enlarged.
const MAX_WIDTH: u32 = 480;

/// One cover is made at a time: a grid asks for many at once, and each may
/// hold a whole file and its decoded pixels.
static GENERATING: Mutex<()> = Mutex::new(());

impl Workspace {
    /// The cover of the document `id` as a JPEG, or `None` when it has none:
    /// another format, protected, invalid, unreadable or too large.
    pub fn document_cover(&self, id: Uuid) -> Result<Option<Vec<u8>>> {
        let doc = self.document(id)?;
        if doc.protected || !doc.valid || !has_cover(doc.format) {
            return Ok(None);
        }
        let (doc, file, full) = self.open_valid(id)?;
        let facts = FileFacts::read(&full)?;
        let cached = cache::Entry::new(self.tmp_dir(), id, &facts);
        if let Some(cover) = cached.load() {
            return Ok(Some(cover));
        }
        let cover = generate(&doc, file, &full);
        if let Some(cover) = &cover {
            cached.store(self.tmp_dir(), cover);
        }
        Ok(cover)
    }
}

fn has_cover(format: Format) -> bool {
    matches!(
        format,
        Format::Epub | Format::Pdf | Format::Jpeg | Format::Png
    )
}

/// The cover made from `file`; a failure, panics included, is only logged.
fn generate(doc: &Document, file: File, path: &Path) -> Option<Vec<u8>> {
    let _one = GENERATING.lock().unwrap_or_else(PoisonError::into_inner);
    let made = panic::catch_unwind(AssertUnwindSafe(|| {
        let bytes = read_capped(file, path, MAX_DOCUMENT_BYTES)?;
        render(doc, bytes)
    }));
    let made = made.unwrap_or_else(|_| Err(Error::Unreadable));
    made.unwrap_or_else(|error| {
        log::warn!("no cover for document {}: {error}", doc.id);
        None
    })
}

fn render(doc: &Document, bytes: Vec<u8>) -> Result<Option<Vec<u8>>> {
    let read_error = |e| Error::read(doc.id, e);
    match doc.format {
        Format::Epub => {
            let image = cover_image(&bytes).map_err(read_error)?;
            image.map(|image| image::thumbnail(&image)).transpose()
        }
        Format::Pdf => first_page(doc.id, bytes),
        _ => image::thumbnail(&bytes).map(Some),
    }
}

fn first_page(id: Uuid, bytes: Vec<u8>) -> Result<Option<Vec<u8>>> {
    let pdf = open_pdf_owned(bytes, None).map_err(|e| Error::read(id, e))?;
    let Some(page) = pdf.pages().first() else {
        return Ok(None);
    };
    let settings = InterpreterSettings::default();
    let cache = RenderCache::new();
    let page = render_page(page, &cache, &settings, f64::from(MAX_WIDTH));
    page.map(|page| image::encode_rgb(page.rgb, page.width, page.height))
        .transpose()
}
