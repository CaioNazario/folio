//! What a book takes from a PDF: the document model, the outline and the
//! declared language.

use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::hayro_syntax::object::{Dict, String as PdfString};

use super::super::ReadError;
use super::cover::CoverSize;
use super::glyphs::PageContent;
use super::hyphens::{self, Vocabulary};
use super::mono::mark_mono;
use super::outline::{self, OutlineEntry};
use super::{blocks, cover, figures, glyphs, labels, metadata, open, running, text_string};
use crate::model::DocumentModel;

/// The height of the cover of a book, in pixels (spec 08, "Capa").
const BOOK_COVER_HEIGHT: f64 = 1600.0;

/// A PDF read to be turned into a book.
pub struct PdfBook {
    pub model: DocumentModel,
    pub outline: Vec<OutlineEntry>,
    /// The `/Lang` of the catalog, when it looks like a BCP 47 tag.
    pub language: Option<String>,
    /// What each page is called, one per page.
    pub labels: Vec<String>,
    /// The first page as a JPEG, when it could be drawn.
    pub cover: Option<Vec<u8>>,
}

/// [`super::read_pdf_with`], also reading the outline and the language;
/// the PDF is opened and its pages are read once.
pub fn read_pdf_book(
    bytes: &[u8],
    password: Option<&str>,
    on_page: &mut dyn FnMut(usize, usize) -> bool,
) -> Result<PdfBook, ReadError> {
    let pdf = open::open(bytes, password)?;
    // Drawn before the rest is read, so its pixels never add to the book's.
    let cover = cover::cover_of(&pdf, CoverSize::Height(BOOK_COVER_HEIGHT));
    let mut pages = marked(glyphs::pages_with_strokes(&pdf, on_page))?;
    let outline = outline::outline_of(&pdf);
    let mut labels = labels::labels_of(&pdf);
    leave_out_running(&pdf, &mut pages, &mut labels, &outline);
    figures::keep_figures(&pdf, &mut pages, &outline, on_page)?;
    hyphens::show_soft_hyphens(&mut pages);
    let vocabulary = Vocabulary::of(&pages);
    Ok(PdfBook {
        model: model_from(&pdf, pages, Some(&vocabulary)),
        outline,
        language: language_of(&pdf),
        labels,
        cover,
    })
}

/// Takes the running heads and feet out of `pages`; `labels` take the
/// numbers printed in them when the PDF declares none.
fn leave_out_running(
    pdf: &Pdf,
    pages: &mut [PageContent],
    labels: &mut [String],
    outline: &[OutlineEntry],
) {
    let survey = running::Survey::of(pages);
    if !labels::declares_labels(pdf) {
        survey.label_by_printed_numbers(labels);
    }
    let title = metadata::metadata_of(pdf).title;
    survey.leave_out(pages, labels, outline, title.as_deref());
}

/// The `/Lang` of the catalog, when it looks like a BCP 47 tag.
fn language_of(pdf: &Pdf) -> Option<String> {
    declared_language(pdf).filter(|tag| is_tag(tag))
}

/// The `/Lang` of the catalog, as written.
pub(super) fn declared_language(pdf: &Pdf) -> Option<String> {
    let catalog = pdf.xref().get::<Dict<'_>>(pdf.xref().root_id())?;
    let declared = catalog.get::<PdfString<'_>>(b"Lang")?;
    Some(text_string::decode(&declared))
}

/// Whether `tag` looks like a BCP 47 tag: a language of two or three
/// letters, then subtags of one to eight letters or digits.
fn is_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    let language = parts.next().unwrap_or_default();
    (2..=3).contains(&language.len())
        && language.bytes().all(|byte| byte.is_ascii_alphabetic())
        && parts.all(is_subtag)
}

fn is_subtag(part: &str) -> bool {
    (1..=8).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// The document model of an open `pdf`.
pub fn model_of(
    pdf: &Pdf,
    on_page: &mut dyn FnMut(usize, usize) -> bool,
) -> Result<DocumentModel, ReadError> {
    Ok(model_from(pdf, marked(glyphs::pages(pdf, on_page))?, None))
}

/// The `pages` read, with their monospaced fonts marked; `None` when the
/// reading stopped.
fn marked(pages: Option<Vec<PageContent>>) -> Result<Vec<PageContent>, ReadError> {
    let mut pages = pages.ok_or(ReadError::Cancelled)?;
    mark_mono(&mut pages);
    Ok(pages)
}

fn model_from(
    pdf: &Pdf,
    pages: Vec<PageContent>,
    vocabulary: Option<&Vocabulary>,
) -> DocumentModel {
    let (blocks, typography) = blocks::blocks_of(pages, vocabulary);
    DocumentModel {
        metadata: metadata::metadata_of(pdf),
        blocks,
        typography,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readers::pdf::read_pdf;
    use crate::readers::pdf::test_pdf::{pdf_with_info, text};

    #[test]
    fn pdf_book_has_the_same_model_as_read_pdf() {
        let page = vec![text("Ata da reunião", 72.0, 700.0)];
        let bytes = pdf_with_info(&[page.clone(), page], "/Title (Ata)");

        let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();

        assert_eq!(book.model, read_pdf(&bytes, None).unwrap());
    }
}
