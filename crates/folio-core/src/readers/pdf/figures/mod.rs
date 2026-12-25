//! The drawings of a book, kept as images (spec 08, "Regiões como
//! imagem").

mod apply;
mod band;
mod caption;
mod draw;
mod drawing;
mod extent;
mod frames;
mod groups;
mod marks;
mod measures;
mod ornaments;
mod plain;
mod region;
mod reject;
mod runs;
mod strokes;
mod titles;

#[cfg(test)]
mod drawing_tests;
#[cfg(test)]
mod test_drawing;
#[cfg(test)]
mod tests;

use hayro_interpret::hayro_syntax::Pdf;

use super::ReadError;
use super::glyphs::PageContent;
use super::outline::OutlineEntry;
use measures::Measures;
use region::Figure;
pub use strokes::{Stroke, Strokes};

/// Turns each drawing of `pages` into an image. Before drawing a
/// page it asks `on_page(total, total)` whether to go on.
pub fn keep_figures(
    pdf: &Pdf,
    pages: &mut [PageContent],
    outline: &[OutlineEntry],
    on_page: &mut dyn FnMut(usize, usize) -> bool,
) -> Result<(), ReadError> {
    let mut measures = Measures::of(pages);
    measures.titles = titles::titles_of(outline);
    let found = pages.iter_mut().map(|page| figures_of(page, &measures));
    let mut found: Vec<Vec<Figure>> = found.collect();
    drawing::leave_out_ornaments(&mut found, &measures);
    let drawer = draw::Drawer::new(pdf);
    let total = pages.len();
    for (index, (page, figures)) in pages.iter_mut().zip(found).enumerate() {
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

/// The figures of `page`, whose strokes are dropped: the captioned ones,
/// then the drawings apart from them.
fn figures_of(page: &mut PageContent, measures: &Measures) -> Vec<Figure> {
    let mut figures = region::figures_of(page, measures);
    figures.extend(drawing::drawings_of(page, measures, &figures));
    page.strokes = Vec::new();
    figures
}
