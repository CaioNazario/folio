//! How often a book writes each word, and what its cut words say of it.

use std::cmp::Ordering;

use super::super::glyphs::PageContent;
use super::tally::Tally;
use super::words::plain;

const MIN_LETTERS: usize = 3;
const MIN_TIMES: usize = 2;

/// The words of a book.
#[derive(Debug, Default)]
pub struct Vocabulary {
    tally: Tally,
    /// Whether the book cuts words in two at the end of its lines.
    hyphenates: bool,
}

impl Vocabulary {
    /// The words of `pages`; the glyphs of one page at a time are copied.
    pub fn of(pages: &[PageContent]) -> Self {
        let tally = Tally::of(pages);
        let mut vocabulary = Self {
            tally,
            hyphenates: false,
        };
        vocabulary.hyphenates = vocabulary.cuts_more_than_compounds();
        vocabulary
    }

    /// Whether more of the cuts are of words the book writes whole than of
    /// words it writes with the hyphen.
    fn cuts_more_than_compounds(&self) -> bool {
        let (mut whole, mut compounds) = (0, 0);
        for ((p, q), times) in &self.tally.cuts {
            match self.written(p, q) {
                Some(Ordering::Greater) => compounds += times,
                Some(_) => whole += times,
                None => {}
            }
        }
        whole > compounds
    }

    /// How the book writes `p` and `q` elsewhere: `Greater` when more often
    /// with a hyphen than as one word, `None` when never either way.
    fn written(&self, p: &str, q: &str) -> Option<Ordering> {
        let joined = self.times(&format!("{p}{q}"));
        let hyphenated = self.times(&format!("{p}-{q}"));
        let found = joined > 0 || hyphenated > 0;
        found.then(|| hyphenated.cmp(&joined))
    }

    /// Whether the hyphen stays between `p`, at the end of a line, and `q`,
    /// which starts the next.
    pub fn keeps_hyphen(&self, p: &str, q: &str) -> bool {
        // A capital or a digit, which is no word, starts no rest of a word.
        if q.chars().next().is_none_or(char::is_uppercase) {
            return true;
        }
        match self.written(p, q) {
            Some(order) => order == Ordering::Greater,
            None if !self.hyphenates || p.contains('-') => true,
            None => self.is_word(p) && self.is_word(q),
        }
    }

    /// Whether `part` is a word of the book: a short or a single one may be
    /// a piece of anything.
    fn is_word(&self, part: &str) -> bool {
        part.chars().count() >= MIN_LETTERS && self.times(part) >= MIN_TIMES
    }

    fn times(&self, form: &str) -> usize {
        let found = self.tally.words.get(&plain(form).to_lowercase());
        found.copied().unwrap_or_default()
    }
}
