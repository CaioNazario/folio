//! The bars of fractions, which make a line part of a formula whatever it
//! says.

use hayro_interpret::kurbo::Rect;

use super::layout::Layout;
use super::rows::{Row, box_of};
use crate::readers::pdf::glyphs::Glyph;

/// A bar is a rule thinner than this, in points,
const THICK: f64 = 1.5;
/// narrower than this share of the width of the prose.
const LONG: f64 = 0.6;
/// It is this close over or under a letter, in body sizes.
const NEAR: f64 = 0.6;
/// A letter stands this high over its baseline, in sizes: a rule under it is
/// no lower than the baseline, one over it no lower than this.
const HIGH: f64 = 0.6;
/// A line starts off the margin past this many body sizes from it.
const OFF_MARGIN: f64 = 0.5;

/// Whether `row` is off the margin and every letter of it is just over or
/// just under a bar among `strokes`.
pub fn of_fraction(row: &Row, strokes: &[Rect], layout: &Layout) -> bool {
    let off_margin = row.area().x0 > layout.margin + layout.body * OFF_MARGIN;
    let bars: Vec<&Rect> = strokes.iter().filter(|s| is_bar(s, layout)).collect();
    let on_bar = |glyph| bars.iter().any(|bar| beside(glyph, bar, layout.body));
    off_margin && row.glyphs().all(on_bar)
}

fn is_bar(stroke: &Rect, layout: &Layout) -> bool {
    stroke.height() < THICK && stroke.width() < layout.width * LONG
}

/// Whether `bar` is under or over the middle of `glyph`, close to it.
fn beside(glyph: &Glyph, bar: &Rect, body: f64) -> bool {
    let middle = (glyph.x + glyph.end) / 2.0;
    let letter = box_of(glyph);
    let under = bar.y0 >= glyph.y && bar.y0 - letter.y1 <= body * NEAR;
    let over = bar.y1 <= glyph.y - glyph.size * HIGH && letter.y0 - bar.y1 <= body * NEAR;
    (bar.x0 - 1.0..=bar.x1 + 1.0).contains(&middle) && (under || over)
}
