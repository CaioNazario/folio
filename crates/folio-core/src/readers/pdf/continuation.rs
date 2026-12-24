//! Lines wholly in a monospaced font that only carry on a sentence of the
//! prose, told apart from code blocks (spec 07, "Código no PDF").

use std::collections::BTreeMap;

use super::code::{first_visible, is_code};
use super::glyphs::Glyph;
use super::headings::key;
use super::lines::Line;

/// A line that fills this share of the text width is full: the sentence
/// may go on below it.
const FULL_LINE: f64 = 0.8;
/// A distance this far over the leading of the prose is still the leading.
const LEADING_SLACK: f64 = 1.08;
/// A line of prose that ends in one of these closes its sentence or
/// announces the code.
const SENTENCE_ENDS: [char; 4] = ['.', ':', '!', '?'];
/// A line that starts this many points off the margin is still on it.
const MARGIN_SLACK: f64 = 1.0;
/// At least this many lines reach the right edge...
const EDGE_LINES: usize = 3;
/// ... and at least this percentage of the lines of prose.
const EDGE_PERCENT: usize = 2;
/// The leading, in font sizes, of a size with no two lines to measure.
const USUAL_LEADING: f64 = 1.2;
/// Lines this many font sizes apart or more say nothing about the leading.
const WIDEST_LEADING: f64 = 2.0;

/// The paragraph a code line may carry on.
pub struct Paragraph<'a> {
    pub lines: &'a [Line],
    /// Where its lines start, in points.
    pub margin: f64,
    /// The font size of its first line.
    pub size: f64,
    /// A list item: its margin is where its text starts.
    pub item: bool,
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
        Self {
            right_edge: right_edge(pages),
            leadings: leadings(pages),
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

    /// Whether the last line of `paragraph` is prose that fills its width.
    fn runs_on(&self, paragraph: &Paragraph) -> bool {
        let width = self.right_edge as f64 - paragraph.margin;
        let full = paragraph.margin + width * FULL_LINE;
        let last = paragraph.lines.last().filter(|line| !is_code(line));
        let glyph = last.and_then(last_visible);
        glyph.is_some_and(|glyph| glyph.end >= full && !closes_sentence(glyph))
    }

    fn leading(&self, size: f64) -> f64 {
        let measured = self.leadings.get(&key(size));
        measured.map_or(size * USUAL_LEADING, |&tenths| tenths as f64 / 10.0)
    }
}

/// Whether `glyph` closes a sentence: punctuation in the code font is part
/// of the code, which may be split right after it.
fn closes_sentence(glyph: &Glyph) -> bool {
    !glyph.mono && glyph.text.ends_with(SENTENCE_ENDS)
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

fn last_visible(line: &Line) -> Option<&Glyph> {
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
fn leadings(pages: &[Vec<Line>]) -> BTreeMap<i64, i64> {
    let mut samples: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for pair in pages.iter().flat_map(|page| page.windows(2)) {
        if let Some(sample) = leading_sample(&pair[0], &pair[1]) {
            *samples.entry(sample).or_default() += 1;
        }
    }
    most_common(samples)
}

/// The size and distance of two lines of prose that follow each other.
fn leading_sample(above: &Line, below: &Line) -> Option<(i64, i64)> {
    let size = above.size();
    let gap = below.y() - above.y();
    let follows = key(size) == key(below.size()) && gap > 0.0 && gap < size * WIDEST_LEADING;
    let prose = is_written_prose(above) && is_written_prose(below);
    (follows && prose).then(|| (key(size), key(gap)))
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
mod tests {
    use super::*;
    use crate::readers::pdf::glyphs_of;
    use crate::readers::pdf::lines::lines_of;
    use crate::readers::pdf::test_pdf::{pdf, text};

    /// A page with the same short header over one line of ragged text.
    fn page(body: &str) -> Vec<Line> {
        let texts = vec![text("Capítulo", 72.0, 760.0), text(body, 72.0, 700.0)];
        lines_of(glyphs_of(&pdf(&[texts])))
    }

    #[test]
    fn right_edge_of_ragged_text_ignores_a_repeated_header() {
        let bodies = [
            "O programa soma os valores de cada parcela",
            "e guarda o total numa variável que depois",
            "será mostrada a quem pediu a conta inteira,",
            "com os centavos arredondados",
        ];
        let pages: Vec<Vec<Line>> = bodies.iter().map(|body| page(body)).collect();
        let mut ends: Vec<f64> = pages
            .iter()
            .filter_map(|p| Some(last_visible(&p[1])?.end))
            .collect();
        ends.sort_by(|a, b| b.total_cmp(a));
        assert_eq!(right_edge(&pages), ends[2].round() as i64);
    }
}
