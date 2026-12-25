//! The list marker that starts a line of a cell. More is one here than in
//! running text: a cell has no indentation to tell an item apart.

use crate::readers::pdf::glyphs::Glyph;
use crate::readers::pdf::lines::Line;
use crate::readers::pdf::lists::marker_of;

/// Shapes that only ever mark an item.
const SHAPES: [char; 5] = ['●', '○', '■', '□', '➢'];
/// Bullets that mark an item when nothing else is on their line, and the
/// signs that only do before a blank.
const BULLETS: [char; 3] = ['•', '◦', '▪'];
const SIGNS: [char; 3] = ['–', '-', '*'];
/// A blank wider than this share of the size sets a marker apart.
const APART: f64 = 0.05;

/// Whether `line` starts with the marker of an item.
pub fn starts_item(line: &Line) -> bool {
    let numbered = || marker_of(&line.pieces().first()?.text);
    numbered().is_some() || starts_with_bullet(line)
}

fn starts_with_bullet(line: &Line) -> bool {
    let mut glyphs = line.glyphs().iter();
    let Some(first) = glyphs.find(|glyph| !glyph.text.trim().is_empty()) else {
        return false;
    };
    let Some(mark) = first.text.chars().next() else {
        return false;
    };
    let set_apart = |next: Option<&Glyph>| match next {
        Some(next) => next.text.starts_with(' ') || is_apart(first, next),
        None => BULLETS.contains(&mark),
    };
    let listed = BULLETS.contains(&mark) || SIGNS.contains(&mark);
    SHAPES.contains(&mark) || listed && set_apart(glyphs.next())
}

/// Whether `next` is in another font than `mark` and a blank away from it.
fn is_apart(mark: &Glyph, next: &Glyph) -> bool {
    (next.font, next.face.style) != (mark.font, mark.face.style)
        && next.x - mark.end > mark.size * APART
}
