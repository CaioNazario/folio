//! What a page shows: lines of text and images wholly outside its visible
//! area are left out.

use super::Glyph;
use crate::readers::pdf::lines::Line;
use hayro_interpret::kurbo::Rect;

/// How far below the baseline a glyph reaches, as a share of its size.
const DESCENT: f64 = 0.25;

/// Whether any glyph of `line` shows inside `area`. The line is the unit,
/// so the end of one that runs off the page is not lost.
pub fn shows_line(area: Rect, line: &Line) -> bool {
    line.glyphs().iter().any(|glyph| shows_glyph(area, glyph))
}

/// Whether any of `glyph` shows inside `area`, its edges included.
fn shows_glyph(area: Rect, glyph: &Glyph) -> bool {
    let top = glyph.y - glyph.size;
    let bottom = glyph.y + DESCENT * glyph.size;
    // `end` is left of `x` in right to left or turned text.
    shows(area, Rect::new(glyph.x, top, glyph.end, bottom))
}

/// Whether `part` touches `area`; never when a coordinate is not finite.
pub fn shows(area: Rect, part: Rect) -> bool {
    // Checked before `abs`, whose `min` and `max` swallow a NaN.
    if !part.is_finite() {
        return false;
    }
    let part = part.abs();
    part.x0 <= area.x1 && part.x1 >= area.x0 && part.y0 <= area.y1 && part.y1 >= area.y0
}

#[cfg(test)]
mod tests;
