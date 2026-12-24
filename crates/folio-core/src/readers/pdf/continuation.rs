//! Lines wholly in a monospaced font that only carry on a sentence of the
//! prose, told apart from code blocks (spec 07, "Código no PDF").
//!
//! Also tells where a line of prose starts a paragraph of its own.

use std::collections::BTreeMap;

use super::code::{first_visible, is_code};
use super::glyphs::Glyph;
use super::headings::key;
use super::lines::Line;
use super::running::has_dot_leader;

/// A line that fills this share of the text width is full: the sentence
/// may go on below it.
const FULL_LINE: f64 = 0.8;
/// Baselines farther apart than this share of the font size (1.5 times
/// the usual leading of 1.2) are far apart: only a full line goes on below.
pub const PARAGRAPH_GAP: f64 = 1.8;
/// The narrowest column of a book, in font sizes: a title stays below it.
pub const COLUMN: f64 = 15.0;
/// Glyphs farther apart than this, in font sizes, are not words of a
/// sentence.
const WIDEST_BLANK: f64 = 2.0;
/// A distance this far over the leading of the prose is still the leading.
const LEADING_SLACK: f64 = 1.08;
/// A line of prose that ends in one of these closes its sentence or
/// announces the code.
const SENTENCE_ENDS: [char; 4] = ['.', ':', '!', '?'];
/// What may come after the punctuation that closes a sentence.
const CLOSERS: [char; 7] = ['”', '’', '"', '\'', '»', ')', ']'];
/// A line that starts this many points off the margin is still on it.
const MARGIN_SLACK: f64 = 1.0;
/// At least this many lines reach the right edge...
const EDGE_LINES: usize = 3;
/// ... and at least this percentage of the lines of prose.
const EDGE_PERCENT: usize = 2;
/// The leading, in font sizes, of a size with no two lines to measure.
const USUAL_LEADING: f64 = 1.2;
/// Lines this many font sizes apart or more say nothing about the leading.
const WIDEST_LEADING: f64 = 2.5;

/// A line farther than this over the leading is set apart from the one
/// above.
const PARAGRAPH_SKIP: f64 = 1.15;
/// A first line starts this many font sizes right of the margin.
const INDENT: std::ops::RangeInclusive<f64> = 0.8..=3.0;

/// The paragraph a line may carry on.
pub struct Paragraph<'a> {
    pub lines: &'a [Line],
    /// Where its lines start, in points.
    pub margin: f64,
    /// The font size of its first line.
    pub size: f64,
    /// A list item: its margin is where its text starts.
    pub item: bool,
    /// Its first line was set in from the paragraph above.
    pub indented: bool,
}

/// Where the prose of a document ends and how far apart its lines are.
pub struct ProseMeasures {
    /// The right edge of the text, in points.
    right_edge: i64,
    /// The leading of each size: both as a [`key`].
    leadings: BTreeMap<i64, i64>,
}

impl ProseMeasures {
    /// The measures of the document whose pages have these lines.
    pub fn of(pages: &[Vec<Line>]) -> Self {
        let right_edge = right_edge(pages);
        Self {
            right_edge,
            leadings: leadings(pages, right_edge),
        }
    }

    /// Whether `line` carries on the sentence of `paragraph`: a lone
    /// code line, since with `next` right below it, it starts a listing.
    pub fn wraps(&self, paragraph: &Paragraph, line: &Line, next: Option<&Line>) -> bool {
        let leading = self.leading(paragraph.size) * LEADING_SLACK;
        let listing = next.is_some_and(|next| is_code(next) && follows(line, next, leading));
        !listing
            && self.runs_on(paragraph)
            && follows_last(paragraph, line, leading)
            && on_margin(paragraph, line)
    }

    /// Whether the line of prose `line` starts a paragraph of its own
    /// right below `paragraph`.
    pub fn opens_paragraph(&self, paragraph: &Paragraph, line: &Line) -> bool {
        let offset = start_of(line) - paragraph.margin;
        let apart = self.leading(paragraph.size) * PARAGRAPH_SKIP;
        let set_apart = !follows_last(paragraph, line, apart) && !self.runs_on(paragraph);
        if paragraph.item {
            return set_apart && offset < -MARGIN_SLACK;
        }
        let next_indented = paragraph.indented && aligned_with_lone_line(paragraph, line);
        let set_in = INDENT.contains(&(offset / paragraph.size)) || next_indented;
        let opens = set_in || starts_term(paragraph, line);
        set_apart || opens && paragraph.lines.last().is_some_and(closes_sentence)
    }

    /// Whether `line` is as close below `paragraph`, whose last line is
    /// full, as the lines of its size usually are.
    pub fn keeps_leading(&self, paragraph: &Paragraph, line: &Line) -> bool {
        let apart = self.leading(paragraph.size) * PARAGRAPH_SKIP;
        let last = paragraph.lines.last();
        let full = last.is_some_and(|last| fills_column(last, paragraph.margin, self.right_edge));
        follows_last(paragraph, line, apart) && full
    }

    /// Whether the last line of `paragraph` is prose that fills its width.
    pub fn runs_on(&self, paragraph: &Paragraph) -> bool {
        let last = paragraph.lines.last();
        last.is_some_and(|line| {
            is_full(line, paragraph.margin, self.right_edge) && !closes_sentence(line)
        })
    }

    pub fn leading(&self, size: f64) -> f64 {
        let measured = self.leadings.get(&key(size));
        measured.map_or(size * USUAL_LEADING, |&tenths| tenths as f64 / 10.0)
    }
}

/// Whether `line`, of the text that starts at `margin`, is prose that
/// reaches near the `right_edge`.
fn is_full(line: &Line, margin: f64, right_edge: i64) -> bool {
    let full = margin + (right_edge as f64 - margin) * FULL_LINE;
    !is_code(line) && last_visible(line).is_some_and(|glyph| glyph.end >= full)
}

/// Whether `line` is full and as wide as a column, sure enough to tell that
/// a line set far below it goes on: a short document has no width to tell by.
fn fills_column(line: &Line, margin: f64, right_edge: i64) -> bool {
    let wide = |glyph: &Glyph| glyph.end - margin >= line.size() * COLUMN;
    let full = is_full(line, margin, right_edge) && last_visible(line).is_some_and(wide);
    full && !is_contents(Some(line)) && !has_wide_blank(line)
}

/// Whether two neighbour words of `line` stand far apart, as a title and its
/// page number do in contents printed without dots.
fn has_wide_blank(line: &Line) -> bool {
    let visible = line.glyphs().iter().filter(|g| !g.text.trim().is_empty());
    let after = visible.clone().skip(1);
    let widest = line.size() * WIDEST_BLANK;
    visible
        .zip(after)
        .any(|(before, next)| next.x - before.end > widest)
}

/// Whether `line` is an entry of a printed table of contents.
pub fn is_contents(line: Option<&Line>) -> bool {
    let pieces = line.map(Line::pieces).unwrap_or_default();
    let text: String = pieces.iter().map(|piece| piece.text.as_str()).collect();
    has_dot_leader(&text)
}

/// Whether the paragraph that `line` starts below `above` is set in: right
/// of its margin, or under another indented paragraph of one line.
pub fn starts_indented(above: &Paragraph, line: &Line) -> bool {
    let offset = start_of(line) - above.margin;
    let next_indented = above.indented && aligned_with_lone_line(above, line);
    offset >= above.size * INDENT.start() || next_indented
}

fn aligned_with_lone_line(paragraph: &Paragraph, line: &Line) -> bool {
    let [only] = paragraph.lines else {
        return false;
    };
    (start_of(line) - start_of(only)).abs() <= MARGIN_SLACK
}

/// Whether `line` starts on the margin with a term in bold, as the first
/// line of `paragraph` does, below a line that does not end in bold: the next
/// entry of a glossary.
fn starts_term(paragraph: &Paragraph, line: &Line) -> bool {
    let on_margin = (start_of(line) - paragraph.margin).abs() <= MARGIN_SLACK;
    let first = paragraph.lines.first();
    let ends_bold = paragraph.lines.last().is_some_and(ends_in_bold);
    on_margin && !ends_bold && starts_bold(line) && first.is_some_and(starts_bold)
}

fn starts_bold(line: &Line) -> bool {
    first_visible(line).is_some_and(|glyph| glyph.face.style.bold)
}

fn ends_in_bold(line: &Line) -> bool {
    last_visible(line).is_some_and(|glyph| glyph.face.style.bold)
}

/// Whether `line` closes a sentence, quotes and brackets aside:
/// punctuation in the code font is part of the code, which may be split
/// right after it.
pub fn closes_sentence(line: &Line) -> bool {
    let closer = |c: char| c.is_whitespace() || CLOSERS.contains(&c);
    let mut glyphs = line.glyphs().iter().rev();
    let last = glyphs.find(|glyph| !glyph.text.chars().all(closer));
    last.is_some_and(|glyph| {
        !glyph.mono && glyph.text.trim_end_matches(closer).ends_with(SENTENCE_ENDS)
    })
}

/// Whether `line` starts on the margin of `paragraph`. Left of it is
/// outside, but for the first-line indent of a lone line that is no item.
fn on_margin(paragraph: &Paragraph, line: &Line) -> bool {
    let offset = start_of(line) - paragraph.margin;
    let indented = !paragraph.item && paragraph.lines.len() < 2;
    offset <= MARGIN_SLACK && (indented || offset >= -MARGIN_SLACK)
}

/// Where the first visible glyph of `line` starts, since its indentation
/// may be drawn with spaces; a line with none starts nowhere.
pub fn start_of(line: &Line) -> f64 {
    first_visible(line).map_or(f64::INFINITY, |glyph| glyph.x)
}

/// Whether `below` comes after `above`, no farther than `leading`.
fn follows(above: &Line, below: &Line, leading: f64) -> bool {
    let gap = below.y() - above.y();
    gap > 0.0 && gap <= leading
}

fn follows_last(paragraph: &Paragraph, line: &Line, leading: f64) -> bool {
    let last = paragraph.lines.last();
    last.is_some_and(|last| follows(last, line, leading))
}

pub fn last_visible(line: &Line) -> Option<&Glyph> {
    let mut glyphs = line.glyphs().iter().rev();
    glyphs.find(|glyph| !glyph.text.trim().is_empty())
}

fn is_written_prose(line: &Line) -> bool {
    first_visible(line).is_some() && !is_code(line)
}

/// The farthest point that enough lines of prose reach or pass, never
/// more than half of them: in a short document the edge must not be that of
/// the shortest line.
fn right_edge(pages: &[Vec<Line>]) -> i64 {
    let prose = pages.iter().flatten().filter(|line| is_written_prose(line));
    let glyphs = prose.filter_map(last_visible);
    let mut ends: Vec<i64> = glyphs.map(|glyph| glyph.end.round() as i64).collect();
    ends.sort_unstable_by(|a, b| b.cmp(a));
    let share = (ends.len() * EDGE_PERCENT).div_ceil(100);
    let position = share.max(EDGE_LINES).min(ends.len().div_ceil(2));
    let edge = ends.get(position.saturating_sub(1));
    edge.copied().unwrap_or(0)
}

/// The most common distance between two lines of prose of each size.
fn leadings(pages: &[Vec<Line>], right_edge: i64) -> BTreeMap<i64, i64> {
    let mut samples: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for pair in pages.iter().flat_map(|page| page.windows(2)) {
        if let Some(sample) = leading_sample(&pair[0], &pair[1], right_edge) {
            *samples.entry(sample).or_default() += 1;
        }
    }
    most_common(samples)
}

/// The size and distance of two lines of prose that follow each other.
fn leading_sample(above: &Line, below: &Line, right_edge: i64) -> Option<(i64, i64)> {
    let size = above.size();
    let gap = below.y() - above.y();
    let follows = key(size) == key(below.size()) && gap > 0.0 && gap < size * WIDEST_LEADING;
    let close = gap <= size * PARAGRAPH_GAP || fills_column(above, start_of(above), right_edge);
    let prose = is_written_prose(above) && is_written_prose(below);
    (follows && close && prose).then(|| (key(size), key(gap)))
}

/// The distance most samples of each size have; the smallest of a tie.
fn most_common(samples: BTreeMap<(i64, i64), usize>) -> BTreeMap<i64, i64> {
    let mut best: BTreeMap<i64, (usize, i64)> = BTreeMap::new();
    for ((size, gap), count) in samples {
        let kept = best.entry(size).or_insert((count, gap));
        if count > kept.0 {
            *kept = (count, gap);
        }
    }
    best.into_iter()
        .map(|(size, (_, gap))| (size, gap))
        .collect()
}

#[cfg(test)]
mod tests;
