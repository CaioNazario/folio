//! The cover of a document, as the library shows it (spec 17, "Capas").

use std::fs::File;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use crate::documents::{Document, Format};
use crate::readers::ReadError;
use crate::size_limit::{MAX_DOCUMENT_BYTES, read_capped};
use crate::{Error, Result};

mod epub;
mod jpeg;
mod pdf;
mod pdf_codecs;
mod pdf_images;
mod pdf_unfilter;
mod picture;
mod png_pixels;

/// What drawing a cover gives, before its failures become "no cover".
type Drawn = std::result::Result<Option<Vec<u8>>, ReadError>;

/// The box a cover fits in, in pixels: its most width and height.
const WIDTH: u32 = 480;
const HEIGHT: u32 = 1440;

#[cfg(test)]
mod tests;

/// The cover of `doc`, whose file is `file`, open at `path`, as a JPEG;
/// `None` when it has none.
pub fn document_cover(doc: &Document, file: File, path: &Path) -> Result<Option<Vec<u8>>> {
    if !has_cover(doc.format) || doc.protected || !doc.valid {
        return Ok(None);
    }
    let bytes = match read_capped(file, path, MAX_DOCUMENT_BYTES) {
        Err(Error::TooLarge { .. }) => return Ok(None),
        read => read?,
    };
    Ok(contained(doc, || cover_from(doc.format, bytes)))
}

/// The cover `draw` gives. A file it cannot read has none, and neither has one
/// that makes a reader panic: the app goes on (spec 17).
fn contained(doc: &Document, draw: impl FnOnce() -> Drawn) -> Option<Vec<u8>> {
    let drawn = catch_unwind(AssertUnwindSafe(draw))
        .unwrap_or_else(|_| Err(ReadError::Failed("the reader panicked".into())));
    drawn
        .inspect_err(|e| log::warn!("no cover for document {}: {e}", doc.id))
        .unwrap_or_default()
}

/// The cover of the document in `format` whose file holds `bytes`.
fn cover_from(format: Format, bytes: Vec<u8>) -> Drawn {
    let image = match format {
        Format::Pdf => return Ok(pdf::cover_of(bytes)),
        Format::Epub => epub::cover_image(&bytes)?,
        // Only the formats of [`has_cover`] get here.
        _ => Some(bytes),
    };
    let Some(image) = image else {
        return Ok(None);
    };
    picture::cover_of(&image)
}

fn has_cover(format: Format) -> bool {
    matches!(
        format,
        Format::Pdf | Format::Epub | Format::Jpeg | Format::Png
    )
}
