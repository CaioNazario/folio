//! The counts taken of a book, one page at a time; nothing else is kept of
//! it.

use std::collections::HashMap;

use super::super::glyphs::{Glyph, PageContent};
use super::super::lines::{Line, lines_of};
use super::words::{compounds, cut_of, first_of, forms, plain};

/// How often each word is written and each pair of halves is cut.
#[derive(Debug, Default)]
pub struct Tally {
    pub words: HashMap<String, usize>,
    pub cuts: HashMap<(String, String), usize>,
    /// The first half of a word the last line cut.
    open: Option<String>,
}

impl Tally {
    /// The counts of `pages`; the glyphs of one page at a time are copied.
    pub fn of(pages: &[PageContent]) -> Self {
        let mut tally = Self::default();
        for page in pages {
            for line in lines_of(page.glyphs.clone()) {
                tally.count(&line);
            }
            let cells = page.tables.iter().flat_map(|t| t.rows.iter().flatten());
            cells.for_each(|cell| tally.count_cell(cell));
        }
        tally
    }

    /// Counts the words of `line`, but for code and the two halves of a cut
    /// word.
    /// The words of a table cell, which is read on its own.
    fn count_cell(&mut self, cell: &[Glyph]) {
        let open = self.open.take();
        for line in lines_of(cell.to_vec()) {
            self.count(&line);
        }
        self.open = open;
    }

    fn count(&mut self, line: &Line) {
        let pieces = line.pieces().into_iter();
        let prose = pieces.map(|piece| match piece.style.code {
            true => " ".to_string(),
            false => piece.text,
        });
        let text = plain(&prose.collect::<String>());
        let rest = &text[self.close(&text)..];
        for form in compounds(self.open(rest)).flat_map(forms) {
            *self.words.entry(form.to_lowercase()).or_default() += 1;
        }
    }

    /// Ends the cut the line before left open, and gives how much of `text`
    /// it takes.
    fn close(&mut self, text: &str) -> usize {
        let Some(p) = self.open.take() else {
            return 0;
        };
        let q = first_of(text);
        // Only a cut before a small letter says how the book hyphenates.
        if q.chars().next().is_some_and(|first| !first.is_uppercase()) {
            *self.cuts.entry((p, q.to_string())).or_default() += 1;
        }
        q.len()
    }

    /// Leaves open the cut `text` ends with, and gives what comes before it.
    fn open<'t>(&mut self, text: &'t str) -> &'t str {
        let Some(p) = cut_of(text) else {
            return text;
        };
        self.open = Some(p.to_string());
        &text[..text.len() - p.len() - 1]
    }
}
