//! The label of a page, taken out of a running row that stays.

use std::ops::Range;

use super::super::glyphs::Glyph;
use super::super::lines::Line;
use super::rows::{Row, text_of};

/// The glyphs of `line` that write `label` as the first or last word of
/// `row`, with the blanks around them.
pub fn label_in(line: &Line, row: &Row, label: &str) -> Vec<Range<usize>> {
    let text = text_of(line);
    let [leftmost, rightmost] = row.ends.map(|end| end == (line.x(), line.y()));
    let glyphs = line.glyphs().iter().map(|glyph| glyph.text.trim());
    let written: Vec<(usize, &str)> = glyphs.enumerate().filter(|g| !g.1.is_empty()).collect();
    let mut found = Vec::new();
    if leftmost && text.split(' ').next() == Some(label) {
        found.extend(spelling(written.iter().copied(), label));
    }
    if rightmost && text.split(' ').next_back() == Some(label) {
        let backwards: String = label.chars().rev().collect();
        found.extend(spelling(written.iter().rev().copied(), &backwards));
    }
    found.sort_by_key(|range| range.start);
    let found = found.into_iter();
    found.map(|range| with_blanks(line, range)).collect()
}

fn with_blanks(line: &Line, range: Range<usize>) -> Range<usize> {
    let glyphs = line.glyphs();
    let blank = |glyph: &&Glyph| glyph.text.trim().is_empty();
    let before = glyphs[..range.start].iter().rev().take_while(blank).count();
    let after = glyphs[range.end..].iter().take_while(blank).count();
    range.start - before..range.end + after
}

/// The range of the first `glyphs` that together write `word`.
fn spelling<'t>(
    glyphs: impl Iterator<Item = (usize, &'t str)>,
    word: &str,
) -> Option<Range<usize>> {
    let (mut written, mut ends) = (String::new(), None);
    for (index, text) in glyphs {
        written.push_str(text);
        let (low, high) = ends.unwrap_or((index, index));
        ends = Some((low.min(index), high.max(index)));
        if written.len() >= word.len() {
            break;
        }
    }
    let (low, high) = ends.filter(|_| written == word)?;
    Some(low..high + 1)
}
