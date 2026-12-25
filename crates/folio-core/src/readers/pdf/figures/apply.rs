//! The figures of a page, put into its content.

use std::cmp::Ordering;

use hayro_interpret::kurbo::{Point, Rect};

use super::draw::{Cut, Drawer};
use super::region::{Figure, Place};
use super::runs::{Run, SAME_ROW, is_shown, runs_of};
use crate::readers::pdf::glyphs::{Glyph, PageContent};
use crate::readers::pdf::images::PageImage;
use crate::readers::pdf::tables::{self, Found};

/// Baselines this many sizes apart are one row, with its superscripts.
const ROW: f64 = 0.6;

/// Draws the `figures` of the page at `index`, takes out of the text what
/// they and the `tables` hold and puts each in its place. A figure that
/// could not be drawn stays as text.
pub fn place(
    page: &mut PageContent,
    figures: Vec<Figure>,
    tables: Vec<Found>,
    drawer: &Drawer<'_>,
    index: usize,
) {
    let drawn = draw_each(figures, drawer, index);
    let alts: Vec<String> = drawn.iter().map(|d| told(page, &d.0)).collect();
    let regions: Vec<Rect> = drawn.iter().map(|d| d.0.region).collect();
    let mut tables = take_out(page, tables, &regions);
    for table in &mut tables {
        table.after = below_of(page, table.region);
    }
    tables.sort_by(|a, b| {
        (a.after, a.region.y0)
            .partial_cmp(&(b.after, b.region.y0))
            .unwrap_or(Ordering::Equal)
    });
    page.tables = tables;
    for ((figure, image), alt) in drawn.into_iter().zip(alts) {
        put(page, &figure, PageImage { alt, ..image });
    }
    page.images.sort_by_key(|image| image.after);
}

/// The image of each of `figures`; a page with none is not drawn.
fn draw_each(figures: Vec<Figure>, drawer: &Drawer<'_>, index: usize) -> Vec<(Figure, PageImage)> {
    if figures.is_empty() {
        return Vec::new();
    }
    let cuts: Vec<Cut> = figures.iter().map(cut_of).collect();
    let both = figures.into_iter().zip(drawer.draw(index, &cuts));
    both.filter_map(|(figure, image)| Some((figure, image?)))
        .collect()
}

/// What of the page is drawn for `figure`: a formula also says the text
/// size it is shown at.
fn cut_of(figure: &Figure) -> Cut {
    let size = match &figure.place {
        Place::Formula(formula) => Some(formula.body),
        _ => None,
    };
    (figure.region, size)
}

/// What the image of `figure` says when it cannot be shown.
fn told(page: &PageContent, figure: &Figure) -> String {
    match &figure.place {
        Place::Formula(formula) => formula.alt.clone(),
        _ => alt_of(page, figure.region),
    }
}

/// Adds `image` to the page where `figure` goes.
fn put(page: &mut PageContent, figure: &Figure, mut image: PageImage) {
    image.after = match &figure.place {
        &Place::Caption { start, below } => by_caption(page, start, below),
        Place::Height | Place::Formula(_) => below_of(page, figure.region),
    };
    page.images.push(image);
}

/// Before the text of the highest row under `region`, wherever the page
/// draws it.
fn below_of(page: &PageContent, region: Rect) -> usize {
    let under = |g: &&Glyph| is_shown(g) && g.y > region.y1;
    let rows = page.glyphs.iter().filter(under).map(|g| g.y);
    let Some(top) = rows.min_by(f64::total_cmp) else {
        return page.glyphs.len();
    };
    let in_row = |g: &Glyph| under(&g) && g.y - top <= g.size * ROW;
    let first = page.glyphs.iter().position(in_row);
    first.unwrap_or(page.glyphs.len())
}

/// Before the caption that starts at `start`, or after it when the figure is
/// below.
fn by_caption(page: &PageContent, start: (f64, f64), below: bool) -> usize {
    let caption = page.glyphs.iter().position(|g| (g.x, g.y) == start);
    caption.map_or(page.glyphs.len(), |at| at + usize::from(below))
}

/// Whether `glyph` is in `region`, told by the middle of its letter.
pub(super) fn holds(region: Rect, glyph: &Glyph) -> bool {
    let middle = Point::new((glyph.x + glyph.end) / 2.0, glyph.y - glyph.size * 0.3);
    region.contains(middle)
}

/// The text in `region`: a line for each of its rows.
fn alt_of(page: &PageContent, region: Rect) -> String {
    let inside = page
        .glyphs
        .iter()
        .filter(|g| is_shown(g) && holds(region, g));
    let glyphs: Vec<Glyph> = inside.cloned().collect();
    let runs = runs_of(&glyphs);
    let rows = runs.chunk_by(|a, b| (a.y - b.y).abs() <= SAME_ROW);
    let line = |row: &[Run]| {
        let texts: Vec<&str> = row.iter().map(|run| run.text.as_str()).collect();
        texts.join(" ")
    };
    rows.map(line).collect::<Vec<_>>().join("\n")
}

/// Removes from `page` the text and the images in any of `regions`, and the
/// text of the `tables`, which it returns.
fn take_out(
    page: &mut PageContent,
    tables: Vec<Found>,
    regions: &[Rect],
) -> Vec<tables::PageTable> {
    let inside = |glyph: &Glyph| regions.iter().any(|&region| holds(region, glyph));
    let tables = tables::take_out(page, tables, inside);
    let within = |area: Rect| regions.iter().any(|region| region.contains(area.center()));
    page.images.retain(|image| !within(image.area));
    tables
}
