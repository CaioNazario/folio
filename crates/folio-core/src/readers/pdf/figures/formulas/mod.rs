//! The formulas a book displays on lines of their own, kept as images (spec
//! 08, "Regiões como imagem").

mod bars;
mod layout;
mod reach;
mod rows;
mod text;

#[cfg(test)]
mod tests;

use std::collections::HashSet;

use hayro_interpret::kurbo::Rect;

use super::apply::holds;
use super::region::{Figure, Place};
use super::runs::is_shown;
use crate::readers::pdf::glyphs::{Glyph, PageContent};
use crate::readers::pdf::tables::Found;
pub use layout::{Layout, lead_of};
use reach::{Reach, overlap};
use rows::{Row, SMALL, rows_of};

/// What the image of a formula carries besides its region.
pub struct Formula {
    /// What it says, in one line.
    pub alt: String,
    /// The body size of the document, which it is shown at.
    pub body: f64,
}

/// Lines this close, in body sizes, are of one formula.
const ROW_GAP: f64 = 0.55;
/// Baselines closer than this, in body sizes, are stacked.
const STACKED: f64 = 0.95;
/// A formula has this many glyphs and this width, in body sizes, at least.
const GLYPHS: usize = 4;
const WIDTH: f64 = 2.0;

/// The formulas of what `figures` and `tables` leave of `page`.
pub fn formulas_of(
    page: &PageContent,
    figures: &[Figure],
    tables: &[Found],
    layout: &Layout,
) -> Vec<Figure> {
    let body = layout.body;
    let free = left(page, figures, tables).into_iter();
    let rows = rows_of(free.filter(|g| layout.in_column(g)).collect(), body);
    let strokes: Vec<Rect> = page.strokes.iter().map(|stroke| stroke.area()).collect();
    let mut kinds = kinds_of(&rows, layout);
    for (row, text) in rows.iter().zip(&mut kinds) {
        *text &= !bars::of_fraction(row, &strokes, layout);
    }
    let groups = groups(&rows, &kinds, body);
    let reach = Reach::of(&rows, &kinds, layout).over(strokes, taken(figures, tables));
    let formulas = groups
        .iter()
        .filter(|group| is_formula(group, body) && reach.clear(area_of(group)));
    let regions = formulas.map(|group| reach.region(area_of(group)));
    let regions = regions.fold(Vec::new(), merged);
    let figure = |region| figure_of(page, region, body);
    regions.into_iter().map(figure).collect()
}

/// The regions of `figures` and `tables`.
fn taken(figures: &[Figure], tables: &[Found]) -> Vec<Rect> {
    let drawn = figures.iter().map(|figure| figure.region);
    drawn
        .chain(tables.iter().map(|table| table.region))
        .collect()
}

/// `regions` with `new`, which takes in those it overlaps: two that overlap
/// are one formula.
fn merged(mut regions: Vec<Rect>, mut new: Rect) -> Vec<Rect> {
    while let Some(at) = regions.iter().position(|&old| overlap(old, new)) {
        new = new.union(regions.remove(at));
    }
    regions.push(new);
    regions
}

/// The shown glyphs of `page` in no figure and in no table.
fn left<'a>(page: &'a PageContent, figures: &[Figure], tables: &[Found]) -> Vec<&'a Glyph> {
    let cells = tables.iter().flat_map(|table| table.rows.iter().flatten());
    let tabled: HashSet<usize> = cells.flatten().flatten().copied().collect();
    let drawn = |g: &Glyph| figures.iter().any(|figure| holds(figure.region, g));
    let free = page.glyphs.iter().enumerate();
    let free = free.filter(|(index, g)| is_shown(g) && !tabled.contains(index) && !drawn(g));
    free.map(|(_, g)| g).collect()
}

/// Whether each of `rows` is text, from the top.
fn kinds_of(rows: &[Row], layout: &Layout) -> Vec<bool> {
    let mut above = None;
    let kind = |row| {
        let text = text::is_text(row, above, layout);
        if row.size >= layout.body * SMALL {
            above = Some((row, text));
        }
        text
    };
    rows.iter().map(kind).collect()
}

/// The runs of close lines that are not text.
fn groups<'r, 'g>(rows: &'r [Row<'g>], kinds: &[bool], body: f64) -> Vec<&'r [Row<'g>]> {
    let mut groups = Vec::new();
    let mut start = 0;
    for (index, &text) in kinds.iter().enumerate() {
        let close = |above: &[Row]| rows[index].area().y0 - area_of(above).y1 <= body * ROW_GAP;
        let goes_on = index > start && close(&rows[start..index]);
        if !text && goes_on {
            continue;
        }
        groups.extend((index > start).then(|| &rows[start..index]));
        start = index + usize::from(text);
    }
    groups.extend((rows.len() > start).then(|| &rows[start..]));
    groups
}

/// Whether the lines of `group` have a mathematical sign, something stacked
/// and the size of a formula.
fn is_formula(group: &[Row], body: f64) -> bool {
    let glyphs: Vec<&Glyph> = group.iter().flat_map(Row::glyphs).collect();
    let signed = glyphs.iter().any(|g| text::is_sign(g));
    let area = area_of(group);
    signed && is_stacked(group, body) && glyphs.len() >= GLYPHS && area.width() >= body * WIDTH
}

/// Whether the lines have a raised or lowered glyph, a baseline close over
/// another or a piece of a tall bracket.
fn is_stacked(group: &[Row], body: f64) -> bool {
    let raised = group.iter().any(|row| !row.small.is_empty());
    let close = |pair: &[Row]| (0.0..body * STACKED).contains(&(pair[1].y - pair[0].y));
    let mut glyphs = group.iter().flat_map(Row::glyphs);
    raised || group.windows(2).any(close) || glyphs.any(text::is_bracket_piece)
}

fn area_of(group: &[Row]) -> Rect {
    let areas = group.iter().map(Row::area);
    areas.reduce(|a, b| a.union(b)).unwrap_or(Rect::ZERO)
}

/// The figure of the formula in `region`. What it says is all that leaves
/// the text with it, the lines as read, in one, so a book shows no collapsed
/// text for it.
fn figure_of(page: &PageContent, region: Rect, body: f64) -> Figure {
    let gone = page.glyphs.iter();
    let gone = gone.filter(|g| is_shown(g) && holds(region, g));
    let rows: Vec<String> = rows_of(gone.collect(), body)
        .iter()
        .map(Row::text)
        .collect();
    Figure {
        region,
        place: Place::Formula(Formula {
            alt: rows.join(" "),
            body,
        }),
    }
}
