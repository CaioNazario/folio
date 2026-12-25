//! Where the column of a page is and how far apart its lines are.

use hayro_interpret::kurbo::Rect;

use super::super::caption::page_margin;
use super::super::measures::{Measures, most_common};
use super::super::runs::{Run, runs_of};
use crate::readers::pdf::glyphs::{Glyph, PageContent};

/// A line this share of the width of the prose is one of its paragraphs.
const FULL_LINE: f64 = 0.6;
/// Baselines of a paragraph are apart more than a body size and less than
/// this many.
const MOST_LEAD: f64 = 2.2;
/// And this many, when the document does not tell.
const LEAD: f64 = 1.2;
/// The room taken past each side of the column, in body sizes: what is
/// farther is a note of the margin.
const SLACK: f64 = 2.0;

pub struct Layout {
    pub body: f64,
    /// Where the lines of prose of the page start.
    pub margin: f64,
    pub width: f64,
    /// The distance between the baselines of a paragraph.
    pub lead: f64,
}

impl Layout {
    pub fn of(page: &PageContent, measures: &Measures, lead: f64) -> Self {
        Self {
            body: measures.body,
            margin: page_margin(&runs_of(&page.glyphs), measures),
            width: measures.prose_width,
            lead,
        }
    }

    pub fn in_column(&self, glyph: &Glyph) -> bool {
        let (left, right) = self.sides();
        left <= glyph.x && glyph.end <= right
    }

    pub fn holds(&self, area: Rect) -> bool {
        let (left, right) = self.sides();
        left <= area.x0 && area.x1 <= right
    }

    fn sides(&self) -> (f64, f64) {
        let slack = self.body * SLACK;
        (self.margin - slack, self.margin + self.width + slack)
    }
}

/// The most common distance between the lines of the paragraphs of `pages`.
pub fn lead_of(pages: &[PageContent], measures: &Measures) -> f64 {
    let gaps = pages.iter().flat_map(|page| gaps_of(page, measures));
    most_common(gaps).unwrap_or(measures.body * LEAD)
}

fn gaps_of(page: &PageContent, measures: &Measures) -> Vec<f64> {
    let runs = runs_of(&page.glyphs);
    let full = |run: &&Run| run.width() > measures.prose_width * FULL_LINE;
    let lines: Vec<f64> = runs.iter().filter(full).map(|run| run.y).collect();
    let body = measures.body;
    let tenth = |gap: f64| (gap * 10.0).round() / 10.0;
    let gaps = lines.windows(2).map(|pair| tenth(pair[1] - pair[0]));
    gaps.filter(|&gap| body < gap && gap < body * MOST_LEAD)
        .collect()
}
