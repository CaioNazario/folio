//! Test-only helpers: what the pages of a PDF hold, as read.

use super::glyphs::{self, Glyph};
use super::images::PageImage;
use super::open;

/// The glyphs of every page of `bytes`, in content order, for tests that
/// look at where a writer placed its text.
pub(crate) fn glyphs_of(bytes: &[u8]) -> Vec<Glyph> {
    let pdf = open::open(bytes, None).unwrap();
    let pages = glyphs::pages(&pdf, &mut |_, _| true).unwrap();
    pages.into_iter().flat_map(|page| page.glyphs).collect()
}

/// The images of every page of `bytes`, for tests that look at their size
/// and where in the text they were drawn.
pub(crate) fn images_of(bytes: &[u8]) -> Vec<PageImage> {
    let pdf = open::open(bytes, None).unwrap();
    let pages = glyphs::pages(&pdf, &mut |_, _| true).unwrap();
    pages.into_iter().flat_map(|page| page.images).collect()
}
