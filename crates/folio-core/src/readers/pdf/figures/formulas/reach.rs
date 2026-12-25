//! How far the region of a formula reaches past its own lines.

use hayro_interpret::kurbo::Rect;

use super::super::region::gap;
use super::layout::Layout;
use super::rows::{Row, box_of};

/// The middle of the letters of a line, in sizes over its baseline.
const MIDDLE: f64 = 0.3;
/// A stroke this close to a formula, in body sizes, is part of it.
const TOUCH: f64 = 0.25;
/// A letter with this share of its box in a formula is of it.
const CUT: f64 = 0.2;

/// Whether `a` and `b` share some area.
pub fn overlap(a: Rect, b: Rect) -> bool {
    let shared = a.intersect(b);
    shared.width() > 0.0 && shared.height() > 0.0
}

/// What the regions of the formulas of a page grow over, and what stops them.
pub struct Reach<'a> {
    layout: &'a Layout,
    strokes: Vec<Rect>,
    /// The middles of the lines of text.
    lines: Vec<f64>,
    /// The letters of the lines that are not text.
    letters: Vec<Rect>,
    /// The regions of the figures and tables.
    taken: Vec<Rect>,
}

impl<'a> Reach<'a> {
    pub fn of(rows: &[Row], kinds: &[bool], layout: &'a Layout) -> Self {
        let (text, other): (Vec<_>, Vec<_>) = rows.iter().zip(kinds).partition(|(_, text)| **text);
        let middle = |(row, _): &(&Row, &bool)| row.y - row.size * MIDDLE;
        let letters = other.iter().flat_map(|(row, _)| row.glyphs()).map(box_of);
        Self {
            layout,
            strokes: Vec::new(),
            lines: text.iter().map(middle).collect(),
            letters: letters.collect(),
            taken: Vec::new(),
        }
    }

    /// With the `strokes` of the page and what its figures and tables have
    /// `taken` of it.
    pub fn over(self, strokes: Vec<Rect>, taken: Vec<Rect>) -> Self {
        Self {
            strokes,
            taken,
            ..self
        }
    }

    /// Whether no line of text runs through `area` and it is out of every
    /// figure and table.
    pub fn clear(&self, area: Rect) -> bool {
        let crossed = self.lines.iter().any(|&y| area.y0 < y && y < area.y1);
        !crossed && !self.taken.iter().any(|&taken| overlap(taken, area))
    }

    /// The region of the formula whose lines are in `area`: with the strokes
    /// that touch it and the whole of the letters it cuts, until there are no
    /// more.
    pub fn region(&self, area: Rect) -> Rect {
        let mut region = self.stroked(area);
        loop {
            let next = self.stroked(self.whole(region));
            if next == region || !self.clear(next) {
                return region;
            }
            region = next;
        }
    }

    /// `region` with the strokes that touch it, such as the bar of a
    /// fraction, but for those that leave the column or lead into a line of
    /// text.
    fn stroked(&self, region: Rect) -> Rect {
        let own = self
            .strokes
            .iter()
            .filter(|&&stroke| self.layout.holds(stroke));
        own.fold(region, |region, &stroke| {
            let touches = gap(region, stroke) <= self.layout.body * TOUCH;
            let with = region.union(stroke);
            if touches && self.clear(with) {
                with
            } else {
                region
            }
        })
    }

    /// `region` with the letters its edge cuts.
    fn whole(&self, region: Rect) -> Rect {
        let cut = |letter: &&Rect| {
            let shared = letter.intersect(region);
            let area = shared.width().max(0.0) * shared.height().max(0.0);
            area > 0.0 && area >= letter.area() * CUT
        };
        let cut = self.letters.iter().filter(cut);
        cut.fold(region, |region, &letter| region.union(letter))
    }
}
