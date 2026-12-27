//! The first page of a PDF, drawn at the size of a cover.

use hayro_interpret::InterpreterSettings;
use hayro_interpret::hayro_syntax::page::Page;

use super::{HEIGHT, WIDTH, jpeg, pdf_images};
use crate::readers::{PdfCoverSize, open_pdf_owned, pdf_first_page};

/// The side, in points, under which a page box has no area.
const SMALLEST_SIDE: f64 = 0.001;

/// The first page of the PDF `bytes` as a JPEG; `None` when it does not open
/// or cannot be drawn.
pub(super) fn cover_of(bytes: Vec<u8>) -> Option<Vec<u8>> {
    cover_within(bytes, pdf_images::BUDGET)
}

/// [`cover_of`] with a rehearsal that may take up to `budget`.
pub(super) fn cover_within(bytes: Vec<u8>, budget: u32) -> Option<Vec<u8>> {
    let pdf = open_pdf_owned(bytes, None)
        .inspect_err(|e| log::warn!("cannot open a PDF for its cover: {e}"))
        .ok()?;
    let page = pdf.pages().first()?;
    if shows_nothing(page) || declares_too_much(page, budget) {
        return None;
    }
    let within = PdfCoverSize::Within(f64::from(WIDTH), f64::from(HEIGHT));
    let (page, _) = pdf_first_page(&pdf, within)?;
    jpeg::encode(&page.rgb, (page.width, page.height), None)
}

/// Whether the crop box leaves nothing of the page, which would be drawn all
/// white.
fn shows_nothing(page: &Page) -> bool {
    let shown = page.intersected_crop_box();
    shown.width() < SMALLEST_SIDE || shown.height() < SMALLEST_SIDE
}

fn declares_too_much(page: &Page, budget: u32) -> bool {
    // The settings `first_page` draws with.
    let settings = InterpreterSettings::default();
    let huge = pdf_images::draws_a_huge_image(page, settings, budget);
    if huge {
        log::warn!("no cover: the first page draws an image above the limit, or too much to check");
    }
    huge
}
