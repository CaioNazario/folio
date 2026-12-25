//! The measures of a document that tell its prose from the rest.

use std::collections::HashMap;

use super::runs::{Run, is_shown, runs_of};
use crate::readers::pdf::glyphs::PageContent;

/// A run wider than this many body sizes is a whole line of the column.
const WIDE: f64 = 15.0;
/// Measures of a document with no text to tell them.
const BODY: f64 = 10.0;
const PROSE_WIDTH: f64 = 400.0;
const MARGIN: f64 = 72.0;

pub struct Measures {
    /// The most common font size.
    pub body: f64,
    pub prose_width: f64,
    /// Where most lines of prose start.
    pub margin: f64,
    /// What a title may end with, from the outline; `None` when the PDF has
    /// none.
    pub titles: Option<Vec<String>>,
}

impl Measures {
    pub fn of(pages: &[PageContent]) -> Self {
        let body = body_of(pages);
        let runs: Vec<Run> = pages
            .iter()
            .flat_map(|page| runs_of(&page.glyphs))
            .collect();
        let wide: Vec<&Run> = runs
            .iter()
            .filter(|run| run.width() > body * WIDE)
            .collect();
        let starts = wide.iter().map(|run| run.x0.round());
        Self {
            body,
            prose_width: prose_width(&wide, runs.len()),
            margin: most_common(starts).unwrap_or(MARGIN),
            titles: None,
        }
    }
}

fn body_of(pages: &[PageContent]) -> f64 {
    let glyphs = pages.iter().flat_map(|page| &page.glyphs);
    let sizes = glyphs
        .filter(|g| is_shown(g))
        .map(|g| (g.size * 10.0).round() / 10.0);
    most_common(sizes).unwrap_or(BODY)
}

/// The width that one run in ten of all `runs` reaches.
fn prose_width(wide: &[&Run], runs: usize) -> f64 {
    let mut widths: Vec<f64> = wide.iter().map(|run| run.width()).collect();
    widths.sort_by(f64::total_cmp);
    let from_end = runs.div_ceil(10).max(1);
    let index = widths.len().saturating_sub(from_end);
    widths.get(index).copied().unwrap_or(PROSE_WIDTH)
}

/// The value found most often; of a tie, the smallest.
pub fn most_common(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for value in values {
        *counts.entry(value.to_bits()).or_default() += 1;
    }
    let tallied = counts
        .into_iter()
        .map(|(bits, count)| (f64::from_bits(bits), count));
    let most = tallied.max_by(|a, b| a.1.cmp(&b.1).then(b.0.total_cmp(&a.0)));
    most.map(|(value, _)| value)
}
