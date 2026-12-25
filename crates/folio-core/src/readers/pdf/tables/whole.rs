//! A table drawn as an image takes the bands next to it that are still part
//! of it, as a merged header.

use hayro_interpret::kurbo::Rect;

use super::grow::band;
use super::levels::{Candidate, merged};
use super::{Found, Page};
use crate::readers::pdf::figures::runs::is_shown;

/// An edge this close across to an end of the table closes it, in points, and
/// a band is closed by edges that cover this share of its height.
const AT_END: f64 = 4.0;
const CLOSED: f64 = 0.9;

/// Grows each table of `found` that is not rebuilt over the closed bands of
/// `candidate` above and below it that no other table holds.
pub fn grow_images(page: &Page<'_>, candidate: &Candidate, inside: &[usize], found: &mut [Found]) {
    for at in 0..found.len() {
        if found[at].rows.is_some() {
            continue;
        }
        let floor = at.checked_sub(1).map_or(f64::MIN, |i| found[i].region.y1);
        let ceiling = found.get(at + 1).map_or(f64::MAX, |next| next.region.y0);
        let goes = |y0: f64, y1: f64| {
            y0 >= floor && y1 <= ceiling && is_part(page, candidate, inside, (y0, y1))
        };
        grow(&mut found[at].region, &candidate.levels, goes);
    }
}

/// Takes `region` over the `levels` next to it, a band at a time, while the
/// band `goes` with it.
fn grow(region: &mut Rect, levels: &[f64], goes: impl Fn(f64, f64) -> bool) {
    let (top, bottom) = (region.y0, region.y1);
    for &y in levels.iter().rev().skip_while(|&&y| y >= top) {
        if !goes(y, region.y0) {
            break;
        }
        region.y0 = y;
    }
    for &y in levels.iter().skip_while(|&&y| y <= bottom) {
        if !goes(region.y1, y) {
            break;
        }
        region.y1 = y;
    }
}

/// Whether the band from `y0` to `y1` has text and is closed on both sides.
fn is_part(page: &Page<'_>, candidate: &Candidate, inside: &[usize], (y0, y1): (f64, f64)) -> bool {
    let shown = |&i: &usize| is_shown(&page.glyphs[i]);
    let texted = band(page, inside, y0, y1).iter().any(shown);
    let closes = |end: f64| covers(page, end, (y0, y1)) >= (y1 - y0) * CLOSED;
    texted && closes(candidate.x0) && closes(candidate.x1)
}

/// How much of the height from `y0` to `y1` the vertical edges at `x` cover.
pub fn covers(page: &Page<'_>, x: f64, (y0, y1): (f64, f64)) -> f64 {
    let edges = page.edges.vertical.iter();
    let at = edges.filter(|edge| (edge.at - x).abs() <= AT_END);
    let spans = at.map(|edge| (edge.from.max(y0), edge.to.min(y1)));
    let spans = merged(spans.filter(|span| span.1 > span.0).collect(), AT_END);
    spans.iter().map(|span| span.1 - span.0).sum()
}
