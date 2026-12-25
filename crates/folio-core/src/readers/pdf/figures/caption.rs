//! What a run is: a caption, or a line of prose.

use super::measures::{Measures, most_common};
use super::runs::Run;

const LABELS: [&str; 6] = ["Figure", "Fig.", "Figura", "FIGURE", "FIG.", "FIGURA"];
/// A line of prose has at least this many words.
const PROSE_WORDS: usize = 4;
/// And is at least this share of the width of the prose.
pub const PROSE_SHARE: f64 = 0.6;
/// And starts this many body sizes from the margin, at most.
const MARGIN_SLACK: f64 = 2.0;
/// The next line of a text starts this many sizes below, at most.
const NEXT_LINE: f64 = 1.5;
/// Lines whose sizes differ less than this are in the same size, in points.
const SAME_SIZE: f64 = 0.5;
/// The last line of a paragraph starts this many body sizes from the margin,
/// and differs from the body size by this share of it, at most.
const LAST_LINE_SLACK: f64 = 0.5;
const BODY_SLACK: f64 = 0.03;
/// The lines of a caption start this close across the page, in points.
const SAME_START: f64 = 1.0;

/// Whether `text` opens as the caption of a figure does: the label, a number,
/// then punctuation, nothing or a capital.
pub fn is_caption(text: &str) -> bool {
    let rest = LABELS.iter().find_map(|label| text.strip_prefix(label));
    rest.and_then(after_number).is_some_and(ends_a_number)
}

/// What follows the number (`3`, `5.1`, `2-4`) that `text` opens with.
fn after_number(text: &str) -> Option<&str> {
    let digits = |c: char| c.is_ascii_digit();
    let mut rest = text
        .trim_start()
        .strip_prefix(digits)?
        .trim_start_matches(digits);
    while let Some(next) = rest
        .strip_prefix(['.', '-', '–'])
        .and_then(|r| r.strip_prefix(digits))
    {
        rest = next.trim_start_matches(digits);
    }
    Some(rest)
}

fn ends_a_number(rest: &str) -> bool {
    let after = rest.trim_start();
    let spaced = after.len() < rest.len();
    let capital = after.starts_with(char::is_uppercase);
    after.is_empty() || after.starts_with(['.', ':']) || spaced && capital
}

/// Whether `run` has words, not the numbers of an axis or a row of symbols.
pub(super) fn is_worded(run: &Run) -> bool {
    let breaks = |c: char| c.is_whitespace() || ".,;:()“”\"'’".contains(c);
    let words = run.text.split(breaks);
    let is_word = |word: &&str| word.chars().count() >= 2 && word.chars().all(char::is_alphabetic);
    words.filter(is_word).count() >= PROSE_WORDS
}

/// Whether `run` takes the column of a page whose margin is `margin`, as a
/// line of its text does.
fn fills_column(run: &Run, margin: f64, measures: &Measures) -> bool {
    run.width() >= measures.prose_width * PROSE_SHARE
        && (run.x0 - margin).abs() <= measures.body * MARGIN_SLACK
        && !run.is_code()
}

/// Whether `run` is a line of prose of such a page: one that fills the
/// column, or the short one that closes a paragraph.
pub fn is_prose(run: &Run, margin: f64, measures: &Measures) -> bool {
    let fills = fills_column(run, margin, measures);
    is_worded(run) && (fills || closes_paragraph(run, margin, measures))
}

fn closes_paragraph(run: &Run, margin: f64, measures: &Measures) -> bool {
    let body = measures.body;
    let in_place = (run.x0 - margin).abs() <= body * LAST_LINE_SLACK;
    let in_size = (run.size - body).abs() <= body * BODY_SLACK;
    in_place && in_size && !run.is_code() && run.text.ends_with(['.', ':', '!', '?'])
}

/// Where the lines of prose of a page start, or those of the document when
/// it has none: it differs between even and odd pages.
pub fn page_margin(runs: &[Run], measures: &Measures) -> f64 {
    let wide = |run: &&Run| {
        run.width() > measures.prose_width * PROSE_SHARE && is_worded(run) && !run.is_code()
    };
    let starts = runs.iter().filter(wide).map(|run| run.x0.round());
    most_common(starts).unwrap_or(measures.margin)
}

/// Whether `lower` is in the size of `upper` and close under it.
fn follows(upper: &Run, lower: &Run) -> bool {
    let down = lower.y - upper.y;
    let close = down > 0.0 && down <= lower.size * NEXT_LINE;
    close && (upper.size - lower.size).abs() < SAME_SIZE
}

/// Whether `run` is the next line of the prose right above it, as a sentence
/// that wraps at the name of a figure is.
pub fn goes_on(run: &Run, runs: &[Run], margin: f64, measures: &Measures) -> bool {
    runs.iter().any(|above| {
        let aligned = (above.x0 - run.x0).abs() <= measures.body * MARGIN_SLACK;
        follows(above, run) && aligned && is_prose(above, margin, measures)
    })
}

/// Where `caption` and the lines that go on with it start.
pub fn lines_of_caption(caption: &Run, runs: &[Run]) -> Vec<(f64, f64)> {
    let mut last = caption;
    let mut starts = vec![caption.start];
    for run in runs {
        if follows(last, run) && (run.x0 - caption.x0).abs() <= SAME_START {
            starts.push(run.start);
            last = run;
        }
    }
    starts
}
