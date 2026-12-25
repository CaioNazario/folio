//! Lines of contents in boxes, ruled like a table.

use super::Page;
use super::rows::{Row, filled};
use super::split::lines_of_row;
use crate::readers::pdf::figures::runs::runs_of;
use crate::readers::pdf::glyphs::Glyph;

/// Boxes of contents with no drawn divider are this many or more, and the
/// tallest has this many lines.
const BOXES: usize = 4;
const TALL: usize = 3;
/// This many lines of a column, and this share of them, end in a page number.
const NUMBERED: usize = 4;
const SHARE: f64 = 0.8;
/// A title has a word of this many letters, and a page number this many
/// digits at most.
const WORD: usize = 3;
const DIGITS: usize = 4;

/// Whether `rows`, with no drawn divider, are boxes of lines of contents:
/// many of them, and every line of the tallest with two cells.
pub fn is_boxed_contents(page: &Page<'_>, rows: &[Row]) -> bool {
    if rows.len() < BOXES {
        return false;
    }
    let lines = rows.iter().map(|row| lines_of_row(page, row));
    let tallest = lines.max_by_key(Vec::len).unwrap_or_default();
    tallest.len() >= TALL && tallest.iter().all(|line| filled(page, line) >= 2)
}

/// Whether the lines of some column of `rows` end in growing page numbers.
pub fn has_page_numbers(page: &Page<'_>, rows: &[Row]) -> bool {
    let columns = rows.first().map_or(0, Vec::len);
    (0..columns).any(|column| {
        let cell = rows.iter().flat_map(|row| row[column].iter().copied());
        is_numbered(&texts_of(page, cell.collect()))
    })
}

/// The text of each line of the glyphs of a `cell`.
fn texts_of(page: &Page<'_>, cell: Vec<usize>) -> Vec<String> {
    let lines = lines_of_row(page, &vec![cell]);
    let text = |line: Row| {
        let glyphs = line.iter().flatten().map(|&i| page.glyphs[i].clone());
        let glyphs: Vec<Glyph> = glyphs.collect();
        let runs = runs_of(&glyphs);
        let texts: Vec<&str> = runs.iter().map(|run| run.text.as_str()).collect();
        texts.join(" ")
    };
    lines.into_iter().map(text).collect()
}

fn is_numbered(lines: &[String]) -> bool {
    let numbers: Vec<u32> = lines.iter().filter_map(|line| page_number(line)).collect();
    let most = numbers.len() >= NUMBERED && numbers.len() as f64 >= SHARE * lines.len() as f64;
    let growing = numbers.windows(2).all(|pair| pair[0] <= pair[1]);
    most && growing && numbers.first() < numbers.last()
}

/// The number `line` ends in, after a title with a word.
fn page_number(line: &str) -> Option<u32> {
    let line = line.trim_end();
    let title = line.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &line[title.len()..];
    let mut words = title.split(|c: char| !c.is_alphabetic());
    let worded = words.any(|word| word.chars().count() >= WORD);
    let number = (1..=DIGITS).contains(&digits.len()).then_some(digits);
    number.filter(|_| worded)?.parse().ok()
}
