//! The runs that are text of the book, and so of no drawing.

use super::caption::{PROSE_SHARE, is_worded};
use super::region::Sheet;
use super::runs::Run;
use crate::readers::pdf::headings::HEADING_SCALE;
use crate::readers::pdf::outline::OutlineEntry;
use crate::title_keys::{self, Keys};

/// A title has a word with at least this many letters.
const TITLE_WORD: usize = 3;
/// A line starts at the margin when this many body sizes from it, at most.
const AT_MARGIN: f64 = 0.5;

impl Sheet<'_> {
    pub(super) fn is_text(&self, run: &Run) -> bool {
        self.is_sentence(run) || self.is_title(run)
    }

    /// Words, not code, wide or at the margin: any line of prose is one.
    fn is_sentence(&self, run: &Run) -> bool {
        let at_margin = (run.x0 - self.margin).abs() <= self.measures.body * AT_MARGIN;
        let wide = run.width() >= self.measures.prose_width * PROSE_SHARE;
        is_worded(run) && !run.is_code() && (wide || at_margin)
    }

    pub(super) fn is_title(&self, run: &Run) -> bool {
        let large = run.size >= self.measures.body * HEADING_SCALE;
        large && has_word(&run.text) && self.is_listed(&run.text)
    }

    /// Whether the outline has `title`, or the PDF has no outline.
    fn is_listed(&self, title: &str) -> bool {
        let Some(titles) = &self.measures.titles else {
            return true;
        };
        let key = title_keys::key(title);
        titles.iter().any(|entry| entry.ends_with(&key))
    }
}

/// The keys of the entries of `outline`, whole and without their numbers.
pub fn titles_of(outline: &[OutlineEntry]) -> Option<Vec<String>> {
    let entries = outline.iter().map(|entry| Keys::of(&entry.title));
    let keys = entries.flat_map(Keys::accepted).collect();
    (!outline.is_empty()).then_some(keys)
}

fn has_word(text: &str) -> bool {
    let is_word =
        |word: &str| word.chars().count() >= TITLE_WORD && word.chars().all(char::is_alphabetic);
    text.split_whitespace().any(is_word)
}
