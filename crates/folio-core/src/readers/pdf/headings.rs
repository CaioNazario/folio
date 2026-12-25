//! Headings told apart from the body by font size: the body size is the
//! most common one, and each larger size is a heading level.

use std::collections::BTreeMap;

use super::lines::Line;

/// A size at least this many times the body size is a heading.
pub(super) const HEADING_SCALE: f64 = 1.15;
/// The deepest heading level of the model.
const MAX_LEVEL: usize = 6;

/// The heading sizes of a document, largest first.
pub struct Headings {
    sizes: Vec<i64>,
}

impl Headings {
    /// The heading sizes of the document whose pages have these lines.
    pub fn of(pages: &[Vec<Line>]) -> Self {
        let mut counts = SizeCounts::default();
        pages.iter().for_each(|lines| counts.add(lines));
        counts.headings()
    }

    /// The heading level of text in `size`, or `None` for body text.
    /// Sizes past the sixth share the sixth level.
    pub fn level(&self, size: f64) -> Option<u8> {
        let size = key(size);
        let index = self.sizes.binary_search_by(|s| size.cmp(s)).ok()?;
        u8::try_from(index.min(MAX_LEVEL - 1) + 1).ok()
    }
}

/// `size` rounded to tenths of a point, so sizes compare as equal.
pub fn key(size: f64) -> i64 {
    (size * 10.0).round() as i64
}

/// How many glyphs of a document have each size, counted page by page.
#[derive(Default)]
pub struct SizeCounts(BTreeMap<i64, usize>);

impl SizeCounts {
    pub fn add(&mut self, lines: &[Line]) {
        for line in lines {
            *self.0.entry(key(line.size())).or_default() += line.glyph_count();
        }
    }

    /// The sizes well above the one most glyphs have.
    pub fn headings(&self) -> Headings {
        let body = self.0.iter().max_by_key(|(_, count)| **count);
        let threshold = body.map(|(size, _)| *size as f64 * HEADING_SCALE);
        let sizes = self.0.keys().rev().copied();
        let is_heading = |size: &i64| threshold.is_some_and(|least| *size as f64 >= least);
        Headings {
            sizes: sizes.filter(is_heading).collect(),
        }
    }
}
