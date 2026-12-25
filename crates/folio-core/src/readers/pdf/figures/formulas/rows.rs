//! The lines of a page as a formula is looked for in them: by the glyphs in
//! the size of the text, with the smaller ones raised or lowered on them.

use hayro_interpret::kurbo::Rect;

use super::super::measures::most_common;
use crate::readers::pdf::glyphs::Glyph;

/// A glyph under this share of the body size is raised or lowered.
pub const SMALL: f64 = 0.86;
/// Baselines this many body sizes apart are one line.
const SAME_LINE: f64 = 0.12;
/// A smaller glyph is raised or lowered on a line this close, in body sizes,
const RAISED: f64 = 0.75;
/// beside a letter of it: this far out of the letter, or into it.
const OUT: f64 = 3.0;
const IN: f64 = 0.4;
/// A blank wider than this share of the size separates two words.
const WORD_GAP: f64 = 0.15;

pub struct Row<'a> {
    pub main: Vec<&'a Glyph>,
    pub small: Vec<&'a Glyph>,
    pub y: f64,
    pub size: f64,
}

impl<'a> Row<'a> {
    fn of(main: Vec<&'a Glyph>) -> Self {
        let size = most_common(main.iter().map(|g| g.size)).unwrap_or_default();
        Self {
            y: main.first().map_or(0.0, |g| g.y),
            size,
            main,
            small: Vec::new(),
        }
    }

    pub fn glyphs(&self) -> impl Iterator<Item = &'a Glyph> + '_ {
        self.main.iter().chain(&self.small).copied()
    }

    pub fn text(&self) -> String {
        written(self.glyphs().collect())
    }

    /// The text without what is raised or lowered.
    pub fn main_text(&self) -> String {
        written(self.main.clone())
    }

    /// Where the letters are.
    pub fn area(&self) -> Rect {
        let boxes = self.glyphs().map(box_of);
        boxes.reduce(|a, b| a.union(b)).unwrap_or(Rect::ZERO)
    }
}

/// Where the letter of `glyph` is.
pub fn box_of(glyph: &Glyph) -> Rect {
    let top = glyph.y - glyph.size * 0.8;
    Rect::new(glyph.x, top, glyph.end, glyph.y + glyph.size * 0.25)
}

/// `glyphs` from left to right, with a space at each blank.
fn written(mut glyphs: Vec<&Glyph>) -> String {
    glyphs.sort_by(|a, b| a.x.total_cmp(&b.x));
    let (mut text, mut end) = (String::new(), f64::MAX);
    for glyph in glyphs {
        if glyph.x - end > glyph.size * WORD_GAP {
            text.push(' ');
        }
        text.push_str(&glyph.text);
        end = glyph.end;
    }
    text
}

/// The lines of the shown `glyphs`, from the top.
pub fn rows_of<'a>(mut glyphs: Vec<&'a Glyph>, body: f64) -> Vec<Row<'a>> {
    glyphs.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    let (main, small): (Vec<&Glyph>, Vec<&Glyph>) =
        glyphs.into_iter().partition(|g| g.size >= body * SMALL);
    let mut rows = lines(main, body);
    let alone = attach(&mut rows, small, body);
    rows.extend(lines(alone, body));
    rows.sort_by(|a, b| a.y.total_cmp(&b.y));
    rows
}

/// `glyphs`, sorted from the top, in lines by their baselines.
fn lines(glyphs: Vec<&Glyph>, body: f64) -> Vec<Row<'_>> {
    let mut lines: Vec<Vec<&Glyph>> = Vec::new();
    for glyph in glyphs {
        match lines.last_mut() {
            Some(line) if (line[0].y - glyph.y).abs() <= body * SAME_LINE => line.push(glyph),
            _ => lines.push(vec![glyph]),
        }
    }
    lines.into_iter().map(Row::of).collect()
}

/// Puts each of the `small` glyphs on the closest of `rows` it is raised or
/// lowered on; returns those on none.
fn attach<'a>(rows: &mut [Row<'a>], small: Vec<&'a Glyph>, body: f64) -> Vec<&'a Glyph> {
    let mut alone = Vec::new();
    for glyph in small {
        let near = rows.iter_mut().filter(|row| holds(row, glyph, body));
        let off = |row: &&mut Row| (row.y - glyph.y).abs();
        match near.min_by(|a, b| off(a).total_cmp(&off(b))) {
            Some(row) => row.small.push(glyph),
            None => alone.push(glyph),
        }
    }
    alone
}

/// Whether `glyph` is raised or lowered beside a letter of `row`.
fn holds(row: &Row, glyph: &Glyph, body: f64) -> bool {
    let beside = |letter: &&Glyph| {
        let after = glyph.x - letter.end;
        let before = letter.x - glyph.end;
        (-body * IN..=body * OUT).contains(&after)
            || (-body * OUT..=body * IN).contains(&before)
            || (letter.x..=letter.end).contains(&glyph.x)
    };
    (row.y - glyph.y).abs() <= body * RAISED && row.main.iter().any(beside)
}
