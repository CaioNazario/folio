//! The drawings of a book, kept as images (spec 08, "Regiões como
//! imagem").

mod apply;
mod band;
mod caption;
mod draw;
mod drawing;
mod extent;
mod formulas;
mod frames;
mod groups;
pub(super) mod marks;
pub(super) mod measures;
pub(super) mod ornaments;
mod plain;
mod region;
mod reject;
pub(super) mod runs;
pub(super) mod strokes;
mod tabled;
mod titles;

#[cfg(test)]
mod drawing_tests;
#[cfg(test)]
pub(super) mod test_drawing;
#[cfg(test)]
mod tests;

use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::kurbo::Rect;

use super::ReadError;
use super::glyphs::PageContent;
use super::outline::OutlineEntry;
use super::tables::{self, Found};
use formulas::Layout;
use measures::Measures;
use region::Figure;
pub use strokes::{Stroke, Strokes};
use tabled::with_drawn;

/// Turns each drawing of `pages` into an image. Before drawing a
/// page it asks `on_page(total, total)` whether to go on.
pub fn keep_figures(
    pdf: &Pdf,
    pages: &mut [PageContent],
    outline: &[OutlineEntry],
    on_page: &mut dyn FnMut(usize, usize) -> bool,
) -> Result<(), ReadError> {
    let found = found_on(pages, outline);
    let drawer = draw::Drawer::new(pdf);
    let total = pages.len();
    for (index, (page, (figures, tables))) in pages.iter_mut().zip(found).enumerate() {
        if figures.is_empty() && tables.is_empty() {
            continue;
        }
        if !on_page(total, total) {
            return Err(ReadError::Cancelled);
        }
        apply::place(page, figures, tables, &drawer, index);
    }
    Ok(())
}

/// The figures to draw and the tables to rebuild of each of `pages`.
fn found_on(pages: &mut [PageContent], outline: &[OutlineEntry]) -> Vec<(Vec<Figure>, Vec<Found>)> {
    let mut measures = Measures::of(pages);
    measures.titles = titles::titles_of(outline);
    let mut tables: Vec<_> = pages.iter().map(|p| tables::find(p, &measures)).collect();
    let both = pages.iter_mut().zip(&mut tables);
    let found = both.map(|(page, tables)| figures_of(page, &measures, tables));
    let mut found: Vec<Vec<Figure>> = found.collect();
    drawing::leave_out_ornaments(&mut found, &measures);
    let lead = formulas::lead_of(pages, &measures);
    let found = pages.iter_mut().zip(found).zip(tables);
    found
        .map(|((page, figures), tables)| {
            let layout = Layout::of(page, &measures, lead);
            completed(page, figures, tables, &layout)
        })
        .collect()
}

/// `figures` with an image of each table that cannot be rebuilt and of each
/// formula in what they leave of `page`, whose strokes are dropped.
fn completed(
    page: &mut PageContent,
    figures: Vec<Figure>,
    mut tables: Vec<Found>,
    layout: &Layout,
) -> (Vec<Figure>, Vec<Found>) {
    let mut figures = with_drawn(figures, &mut tables);
    let formulas = formulas::formulas_of(page, &figures, &tables, layout);
    figures.extend(formulas);
    page.strokes = Vec::new();
    (figures, tables)
}

/// The figures of `page`: the captioned ones,
/// then the drawings apart from them. A table that a captioned figure covers
/// leaves `tables`.
fn figures_of(page: &mut PageContent, measures: &Measures, tables: &mut Vec<Found>) -> Vec<Figure> {
    let mut figures = region::figures_of(page, measures);
    tabled::settle(tables, &figures);
    let regions: Vec<Rect> = tables.iter().map(|table| table.region).collect();
    figures.extend(drawing::drawings_of(page, measures, &figures, &regions));
    figures
}
