//! The drawn tables of a book (spec 08, "Tabelas").

mod borders;
mod columns;
mod contents;
mod edges;
mod grow;
mod levels;
mod marker;
mod place;
mod read;
mod rows;
mod split;
mod verdict;
mod whole;

#[cfg(test)]
mod tests;

use hayro_interpret::kurbo::Rect;

use super::figures::measures::Measures;
use super::figures::runs::{Run, runs_of};
use super::figures::strokes::Stroke;
use super::glyphs::{Glyph, PageContent};
use super::images::PageImage;
pub use place::{PageTable, take_out};
pub use read::table_block;

/// A table found on a page.
pub struct Found {
    pub region: Rect,
    /// The glyphs of each cell of each row, by their index on the page;
    /// `None` for a table that cannot be rebuilt and becomes an image.
    pub rows: Option<Vec<Vec<Vec<usize>>>>,
}

/// What the tables of one page are looked for in.
struct Page<'a> {
    glyphs: &'a [Glyph],
    strokes: &'a [Stroke],
    images: &'a [PageImage],
    runs: Vec<Run>,
    measures: &'a Measures,
    edges: edges::Edges,
    body: f64,
}

/// The tables `page` draws.
pub fn find<'a>(page: &'a PageContent, measures: &'a Measures) -> Vec<Found> {
    if page.strokes.is_empty() {
        return Vec::new();
    }
    let sheet = Page::of(page, measures);
    let candidates = levels::candidates(&sheet.edges.horizontal, sheet.body);
    let found = candidates.iter().flat_map(|c| grow::tables(&sheet, c));
    outermost(found.collect())
}

impl<'a> Page<'a> {
    fn of(page: &'a PageContent, measures: &'a Measures) -> Self {
        let runs = runs_of(&page.glyphs);
        let borders = borders::borders_of(&page.strokes, &runs);
        Self {
            glyphs: &page.glyphs,
            strokes: &page.strokes,
            images: &page.images,
            runs,
            measures,
            edges: edges::edges_of(&borders, measures.body),
            body: measures.body,
        }
    }
}

/// `tables` without those that overlap a larger one.
fn outermost(mut tables: Vec<Found>) -> Vec<Found> {
    tables.sort_by(|a, b| b.region.area().total_cmp(&a.region.area()));
    let mut kept: Vec<Found> = Vec::new();
    for table in tables {
        let overlaps = |old: &Found| {
            let common = old.region.intersect(table.region);
            common.width() > 1.0 && common.height() > 1.0
        };
        if !kept.iter().any(overlaps) {
            kept.push(table);
        }
    }
    kept
}
#[cfg(test)]
mod rules_tests;
#[cfg(test)]
mod verdict_tests;
