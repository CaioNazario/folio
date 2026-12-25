//! The words a PDF cuts at the end of a line, joined back in a book (spec
//! 08, "Texto corrido").

mod address;
mod join;
mod tally;
#[cfg(test)]
mod tests;
mod vocabulary;
mod words;

pub use join::joined;
pub use vocabulary::Vocabulary;

use super::glyphs::PageContent;

/// Writes each soft hyphen drawn in `pages` as the hyphen the page shows.
pub fn show_soft_hyphens(pages: &mut [PageContent]) {
    let glyphs = pages.iter_mut().flat_map(|page| {
        let tables = page.tables.iter_mut().flat_map(|table| &mut table.rows);
        page.glyphs.iter_mut().chain(tables.flatten().flatten())
    });
    for glyph in glyphs.filter(|glyph| glyph.text.contains('\u{ad}')) {
        glyph.text = glyph.text.replace('\u{ad}', "-");
    }
}
