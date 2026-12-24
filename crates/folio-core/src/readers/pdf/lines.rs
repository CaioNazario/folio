//! Glyphs joined into lines of text, with a space where words stand apart.

use std::collections::BTreeMap;

use super::code::{as_code, first_visible, is_code};
use super::fonts::Style;
use super::glyphs::Glyph;
use super::headings::key;
use super::inlines::{Piece, push};

/// A gap wider than this share of the em separates two words.
const WORD_GAP: f64 = 0.15;
/// A baseline that moves more than this share of the font size starts a
/// new line.
const LINE_SHIFT: f64 = 0.5;

/// Glyphs that share a baseline, in content order. Never empty.
#[derive(Debug, Clone)]
pub struct Line {
    glyphs: Vec<Glyph>,
}

impl Line {
    /// Where the line starts, from the left of the page.
    pub fn x(&self) -> f64 {
        self.glyphs[0].x
    }

    /// The baseline, from the top of the page.
    pub fn y(&self) -> f64 {
        self.glyphs[0].y
    }

    /// The size of its first visible glyph in a line of code, or when that
    /// is a letter outside the code font. Otherwise, in a line with such a
    /// letter, the size most letters and digits outside the code font have,
    /// since bullets, icons, note numbers and code may be set in another
    /// one. A space may be set in another too, so it never counts.
    pub fn size(&self) -> f64 {
        let first = first_visible(self);
        let glyph = self.glyph_of_the_prose().filter(|_| !is_code(self));
        glyph.or(first).unwrap_or(&self.glyphs[0]).size
    }

    /// The glyph that gives the size of the prose, in a line that has any.
    fn glyph_of_the_prose(&self) -> Option<&Glyph> {
        let leading = first_visible(self).filter(|glyph| is_prose_letter(glyph));
        let lettered = || self.glyphs.iter().any(is_prose_letter);
        leading.or_else(|| lettered().then(|| self.of_the_prose_size()).flatten())
    }

    /// A glyph of the size most prose glyphs have; of a tie, the biggest.
    fn of_the_prose_size(&self) -> Option<&Glyph> {
        let mut sizes: BTreeMap<i64, (usize, &Glyph)> = BTreeMap::new();
        for glyph in self.glyphs.iter().filter(|glyph| is_prose(glyph)) {
            sizes.entry(key(glyph.size)).or_insert((0, glyph)).0 += 1;
        }
        let most = sizes.into_values().max_by_key(|&(count, _)| count);
        most.map(|(_, glyph)| glyph)
    }

    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }

    pub fn glyph_count(&self) -> usize {
        self.glyphs.len()
    }

    /// The text of the line in styled pieces, with a space wherever a
    /// gap separates words that have no space glyph between them.
    pub fn pieces(&self) -> Vec<Piece> {
        let mut pieces = Vec::new();
        for (i, glyph) in self.glyphs.iter().enumerate() {
            let gap = i > 0 && is_word_gap(&self.glyphs[i - 1], glyph);
            if gap && !pieces.last().is_some_and(|p: &Piece| p.text.ends_with(' ')) {
                push(&mut pieces, self.glyphs[i - 1].face.style, " ");
            }
            let (style, text) = piece_of(&self.glyphs[i]);
            push(&mut pieces, style, &text);
        }
        pieces
    }
}

/// The style and text of a glyph; one in a monospaced font is code.
fn piece_of(glyph: &Glyph) -> (Style, String) {
    let style = Style {
        code: glyph.mono,
        ..glyph.face.style
    };
    if glyph.mono {
        return (style, as_code(&glyph.text).collect());
    }
    (style, glyph.text.to_string())
}

/// Whether `glyph` is a letter or digit, of any alphabet, outside the code
/// font.
fn is_prose(glyph: &Glyph) -> bool {
    !glyph.mono && glyph.text.chars().any(char::is_alphanumeric)
}

/// Whether `glyph` is a letter, of any alphabet, outside the code font.
fn is_prose_letter(glyph: &Glyph) -> bool {
    !glyph.mono && glyph.text.chars().any(char::is_alphabetic)
}

/// `glyphs` split into lines where the baseline moves.
pub fn lines_of(glyphs: Vec<Glyph>) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for glyph in glyphs {
        match lines.last_mut() {
            Some(line) if !is_new_line(line.glyphs.last(), &glyph) => line.glyphs.push(glyph),
            _ => lines.push(Line {
                glyphs: vec![glyph],
            }),
        }
    }
    lines
}

fn is_new_line(previous: Option<&Glyph>, glyph: &Glyph) -> bool {
    previous.is_none_or(|p| (glyph.y - p.y).abs() > p.size * LINE_SHIFT)
}

fn is_word_gap(previous: &Glyph, glyph: &Glyph) -> bool {
    glyph.x - previous.end > previous.em * WORD_GAP && !glyph.text.starts_with(' ')
}
