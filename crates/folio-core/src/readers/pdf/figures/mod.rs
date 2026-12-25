//! The captioned drawings of a book, kept as images (spec 08, "Regiões como
//! imagem").

mod apply;
mod band;
mod caption;
mod draw;
mod groups;
mod marks;
mod measures;
mod ornaments;
mod region;
mod reject;
mod runs;
mod strokes;

#[cfg(test)]
mod test_drawing;
#[cfg(test)]
mod tests;

use hayro_interpret::hayro_syntax::Pdf;

use super::ReadError;
use super::glyphs::PageContent;
use measures::Measures;
pub use strokes::{Stroke, Strokes};

/// Turns each captioned drawing of `pages` into an image. Before drawing a
/// page it asks `on_page(total, total)` whether to go on.
pub fn keep_figures(
    pdf: &Pdf,
    pages: &mut [PageContent],
    on_page: &mut dyn FnMut(usize, usize) -> bool,
) -> Result<(), ReadError> {
    let measures = Measures::of(pages);
    let drawer = draw::Drawer::new(pdf);
    let total = pages.len();
    for (index, page) in pages.iter_mut().enumerate() {
        let figures = region::figures_of(page, &measures);
        page.strokes = Vec::new();
        if figures.is_empty() {
            continue;
        }
        if !on_page(total, total) {
            return Err(ReadError::Cancelled);
        }
        apply::place(page, figures, &drawer, index);
    }
    Ok(())
}
