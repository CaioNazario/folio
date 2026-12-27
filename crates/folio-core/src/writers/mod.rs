//! Writers: turn the document model into a file of one format (spec 08,
//! "Escritores"). They return bytes or text and never touch the disk.

mod csv;
mod docx;
mod epub;
mod image;
mod image_size;
mod md;
mod pdf;
mod txt;

pub(crate) use csv::{SheetCell, used_area, write_sheet_csv};
pub use docx::write_docx;
pub use epub::{
    Book, BookChapter, Contents, Mark, PageStart, TocItem, write_covered_epub, write_epub,
    write_epub_with, write_paged_epub,
};
pub(crate) use image::{
    ImageFacts, ImageWriteError, PageImage, image_facts, jpeg_to_png, over_white, png_to_jpeg,
    write_page_jpeg, write_page_png,
};
pub(crate) use md::model_tree;
pub use md::{MdDocument, MdImage, write_md};
#[cfg(test)]
pub(crate) use pdf::drawn::drawn as pdf_drawn;
pub use pdf::write_pdf;
pub(crate) use pdf::{compose_odt_pdf, jpeg_to_pdf, png_to_pdf};
pub use txt::write_txt;

use jiff::Timestamp;

/// The file name extension of an image of type `mime`, for the files a
/// writer names (`imagem-1.png`).
fn image_extension(mime: &str) -> &str {
    match mime {
        "image/jpeg" => "jpg",
        "image/svg+xml" => "svg",
        _ => mime.rsplit('/').next().unwrap_or(mime),
    }
}

/// `millis` since the Unix epoch as a W3CDTF date in UTC
/// (`CCYY-MM-DDThh:mm:ssZ`).
fn w3cdtf(millis: i64) -> Option<String> {
    let instant = Timestamp::from_millisecond(millis).ok()?;
    Some(instant.strftime("%Y-%m-%dT%H:%M:%SZ").to_string())
}
