//! What a book takes from a PDF: the document model, the outline and the
//! declared language.

use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::hayro_syntax::object::{Dict, String as PdfString};

use super::super::ReadError;
use super::outline::{self, OutlineEntry};
use super::{blocks, glyphs, labels, metadata, open, text_string};
use crate::model::DocumentModel;

/// A PDF read to be turned into a book.
pub struct PdfBook {
    pub model: DocumentModel,
    pub outline: Vec<OutlineEntry>,
    /// The `/Lang` of the catalog, when it looks like a BCP 47 tag.
    pub language: Option<String>,
    /// What each page is called, one per page.
    pub labels: Vec<String>,
}

/// [`super::read_pdf_with`], also reading the outline and the language;
/// the PDF is opened and its pages are read once.
pub fn read_pdf_book(
    bytes: &[u8],
    password: Option<&str>,
    on_page: &mut dyn FnMut(usize, usize) -> bool,
) -> Result<PdfBook, ReadError> {
    let pdf = open::open(bytes, password)?;
    Ok(PdfBook {
        model: model_of(&pdf, on_page)?,
        outline: outline::outline_of(&pdf),
        language: language_of(&pdf),
        labels: labels::labels_of(&pdf),
    })
}

/// The `/Lang` of the catalog.
fn language_of(pdf: &Pdf) -> Option<String> {
    let catalog = pdf.xref().get::<Dict<'_>>(pdf.xref().root_id())?;
    let declared = catalog.get::<PdfString<'_>>(b"Lang")?;
    Some(text_string::decode(&declared)).filter(|tag| is_tag(tag))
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
    let pages = glyphs::pages(pdf, on_page).ok_or(ReadError::Cancelled)?;
    let (blocks, typography) = blocks::blocks_of(pages);
    Ok(DocumentModel {
        metadata: metadata::metadata_of(pdf),
        blocks,
        typography,
    })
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
