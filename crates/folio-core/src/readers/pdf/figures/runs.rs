//! The runs of a page: the pieces of its rows of glyphs, told apart by wide
//! blanks.

use crate::readers::pdf::glyphs::Glyph;

/// Baselines this close are one row, in points.
pub const SAME_ROW: f64 = 2.0;
/// A blank wider than this many sizes starts another run.
const RUN_GAP: f64 = 2.0;
/// A blank wider than this share of the size separates two words.
const WORD_GAP: f64 = 0.15;

/// A piece of a row of text.
#[derive(Debug)]
pub struct Run {
    pub x0: f64,
    pub x1: f64,
    /// The baseline, from the top of the page.
    pub y: f64,
    pub size: f64,
    pub text: String,
    /// How many glyphs it shows, and how many of them are monospaced.
    pub glyphs: usize,
    pub mono: usize,
    /// Where its first glyph starts.
    pub start: (f64, f64),
}

impl Run {
    fn starting(glyph: &Glyph) -> Self {
        Self {
            x0: glyph.x,
            x1: glyph.end,
            y: glyph.y,
            size: glyph.size,
            text: glyph.text.clone(),
            glyphs: 1,
            mono: usize::from(glyph.mono),
            start: (glyph.x, glyph.y),
        }
    }

    fn push(&mut self, glyph: &Glyph) {
        if glyph.x - self.x1 > glyph.size * WORD_GAP {
            self.text.push(' ');
        }
        self.text.push_str(&glyph.text);
        self.x1 = self.x1.max(glyph.end);
        self.glyphs += 1;
        self.mono += usize::from(glyph.mono);
    }

    /// Whether it is a line of code, and not prose that quotes some.
    pub fn is_code(&self) -> bool {
        self.mono * 10 >= self.glyphs * 9
    }

    pub fn width(&self) -> f64 {
        self.x1 - self.x0
    }
}

/// Whether the page shows `glyph` as something to read.
pub fn is_shown(glyph: &Glyph) -> bool {
    !glyph.invisible && !glyph.text.trim().is_empty()
}

/// The runs of `glyphs`, row by row from the top, left to right.
pub fn runs_of(glyphs: &[Glyph]) -> Vec<Run> {
    let mut shown: Vec<&Glyph> = glyphs.iter().filter(|glyph| is_shown(glyph)).collect();
    shown.sort_by(|a, b| {
        (a.y.round(), a.x)
            .partial_cmp(&(b.y.round(), b.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut runs = Vec::new();
    for row in shown.chunk_by_mut(|a, b| (a.y - b.y).abs() <= SAME_ROW) {
        row.sort_by(|a, b| a.x.total_cmp(&b.x));
        split(row, &mut runs);
    }
    runs
}

/// Adds the runs of one `row`, already in order, to `runs`.
fn split(row: &[&Glyph], runs: &mut Vec<Run>) {
    let first = runs.len();
    for glyph in row {
        match runs.get_mut(first..).and_then(<[Run]>::last_mut) {
            Some(run) if glyph.x - run.x1 <= glyph.size * RUN_GAP => run.push(glyph),
            _ => runs.push(Run::starting(glyph)),
        }
    }
}
