//! How far down the levels of a candidate a table goes.

use super::columns::{Columns, columns, drawn, widened};
use super::levels::Candidate;
use super::rows::{Grid, Outcome, assemble};
use super::whole::grow_images;
use super::{Found, Page};
use crate::readers::pdf::figures::runs::is_shown;

/// Glyphs this far past the ends of a table are still its own, in points.
const PAST_END: f64 = 2.0;

/// The height a glyph is told to be at: the middle of its letter.
pub fn middle(glyph: &crate::readers::pdf::glyphs::Glyph) -> f64 {
    glyph.y - glyph.size * 0.3
}

/// The tables of `candidate`, one after the other from the top.
pub fn tables(page: &Page<'_>, candidate: &Candidate) -> Vec<Found> {
    let inside = inside(page, candidate);
    let mut found = Vec::new();
    let mut top = 0;
    while top + 1 < candidate.levels.len() {
        let (outcome, bottom) = tried(page, candidate, &inside, top);
        match outcome {
            Outcome::Table(table) => found.push(table),
            Outcome::Other => {}
            Outcome::Nothing => {
                top += 1;
                continue;
            }
        }
        top = bottom;
    }
    grow_images(page, candidate, &inside, &mut found);
    found
}

/// What a table from the level `top` turns out to be, and its last level.
fn tried(page: &Page<'_>, candidate: &Candidate, inside: &[usize], top: usize) -> (Outcome, usize) {
    let Some((bottom, columns)) = grown(page, candidate, inside, top) else {
        return (Outcome::Nothing, top);
    };
    let grid = Grid {
        levels: &candidate.levels[top..=bottom],
        columns,
    };
    (assemble(page, candidate, inside, grid), bottom)
}

/// The indexes of the glyphs between the ends of `candidate`, from the top.
fn inside(page: &Page<'_>, candidate: &Candidate) -> Vec<usize> {
    let ends = candidate.x0 - PAST_END..=candidate.x1 + PAST_END;
    let within = |&index: &usize| {
        let glyph = &page.glyphs[index];
        ends.contains(&((glyph.x + glyph.end) / 2.0))
    };
    let mut inside: Vec<usize> = (0..page.glyphs.len()).filter(within).collect();
    inside.sort_by(|&a, &b| middle(&page.glyphs[a]).total_cmp(&middle(&page.glyphs[b])));
    inside
}

/// The glyphs of `inside`, sorted from the top, between `y0` and `y1`.
pub fn band<'i>(page: &Page<'_>, inside: &'i [usize], y0: f64, y1: f64) -> &'i [usize] {
    let above = |y: f64| inside.partition_point(|&i| middle(&page.glyphs[i]) <= y);
    let (from, to) = (above(y0), above(y1));
    &inside[from..to.max(from)]
}

/// The last level a table from the level `top` reaches while its columns
/// stay, and where they split.
fn grown(
    page: &Page<'_>,
    candidate: &Candidate,
    inside: &[usize],
    top: usize,
) -> Option<(usize, Columns)> {
    let levels = &candidate.levels;
    let (mut best, mut spans, mut most) = (None, Vec::new(), 0);
    for bottom in top + 1..levels.len() {
        let added = band(page, inside, levels[bottom - 1], levels[bottom]);
        let shown = added.iter().map(|&i| &page.glyphs[i]);
        let shown = shown.filter(|g| is_shown(g)).map(|g| (g.x, g.end));
        if shown.clone().next().is_none() {
            break;
        }
        spans = widened(spans, shown, page.body);
        let height = (levels[top], levels[bottom]);
        let found = columns_of(page, candidate, height, &spans);
        if found.seps.is_empty() || !found.ruled && found.seps.len() < most {
            break;
        }
        most = most.max(if found.ruled { found.seps.len() } else { 0 });
        best = Some((bottom, found));
    }
    best.filter(|(bottom, columns)| columns.ruled || *bottom >= top + 2)
}

/// The columns of the band of `candidate` of that `height`.
fn columns_of(
    page: &Page<'_>,
    candidate: &Candidate,
    height: (f64, f64),
    spans: &[(f64, f64)],
) -> Columns {
    let ends = (candidate.x0, candidate.x1);
    let drawn = drawn(&page.edges.vertical, ends, height);
    columns(drawn, spans, page.body)
}
