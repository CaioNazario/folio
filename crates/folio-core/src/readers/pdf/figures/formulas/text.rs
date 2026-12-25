//! Whether a line is text, which no formula holds.

use std::ops::RangeInclusive;

use super::layout::Layout;
use super::rows::{Row, SMALL};
use crate::captions::is_caption;
use crate::readers::pdf::glyphs::Glyph;

/// The signs of mathematics: the symbols of Unicode (without `|`, `~`, `<`
/// and `>`), Greek and the mathematical alphabets.
const MATH: [RangeInclusive<char>; 14] = [
    '+'..='+',
    '='..='=',
    '¬'..='¬',
    '±'..='±',
    '·'..='·',
    '×'..='×',
    '÷'..='÷',
    '\u{370}'..='\u{3ff}',
    '\u{2190}'..='\u{21ff}',
    '\u{2200}'..='\u{23ff}',
    '\u{27c0}'..='\u{27ff}',
    '\u{2900}'..='\u{2aff}',
    '\u{2b30}'..='\u{2b44}',
    '\u{1d400}'..='\u{1d7ff}',
];

/// Angle brackets and their kin: code writes them too, so they are no sign.
const ANGLES: [RangeInclusive<char>; 3] = [
    '\u{2329}'..='\u{232a}',
    '\u{27e6}'..='\u{27ef}',
    '\u{2983}'..='\u{2998}',
];

/// A line larger than this share of the body size is a title.
const TITLE: f64 = 1.12;
/// A sentence has this many words, taking this share of its characters.
const SENTENCE: usize = 5;
const WORDED: f64 = 0.45;
const FEW_WORDS: usize = 3;
/// A line starts at the margin up to this many body sizes from it.
const AT_MARGIN: f64 = 0.5;
/// The last line of a paragraph is this many leads under the one above.
const PARAGRAPH_LEAD: f64 = 1.25;
/// A line this share of the column wide fills it.
const FILLS: f64 = 0.8;
const FIRST_WORD: usize = 4;
const MARKERS: [char; 6] = ['•', '◦', '▪', '–', '-', '*'];

/// The words of `text`: two letters or more, between blanks and punctuation.
fn words(text: &str) -> Vec<&str> {
    let breaks = |c: char| c.is_whitespace() || ".,;:()[]{}“”\"'’=+|".contains(c);
    let is_word = |word: &&str| word.chars().count() >= 2 && word.chars().all(char::is_alphabetic);
    text.split(breaks).filter(is_word).collect()
}

/// Whether `row` is text: prose, or a line that goes on from it, or a
/// title. `above` is the line in the size of the text over it, and whether
/// that one is text.
pub fn is_text(row: &Row, above: Option<(&Row, bool)>, layout: &Layout) -> bool {
    let body = layout.body;
    let main = row.main_text();
    let named = is_caption(&main) || is_item(&main);
    if is_listing(row) || named || row.size > body * TITLE || is_sentence(&row.text()) {
        return true;
    }
    if row.size < body * SMALL {
        return words(&main).len() >= FEW_WORDS;
    }
    is_sentence(&main) || is_prose(row, &main, above, layout)
}

/// Whether `row` is of code: mostly monospaced, with no sign out of it.
fn is_listing(row: &Row) -> bool {
    let mono = row.glyphs().filter(|g| g.mono).count();
    mono * 2 > row.glyphs().count() && !row.glyphs().any(is_sign)
}

/// Whether `text` starts as an item of a list: a number or a letter with
/// `.` or `)`, or a marker, alone or before a blank.
fn is_item(text: &str) -> bool {
    let first = text.split_whitespace().next().unwrap_or_default();
    let marker = first.chars().count() == 1 && first.contains(MARKERS);
    marker || first.strip_suffix(['.', ')']).is_some_and(names_an_item)
}

/// A number of up to three digits, or one letter, which may open with `(`.
fn names_an_item(name: &str) -> bool {
    let digits = (1..=3).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_digit());
    let letter = name.strip_prefix('(').unwrap_or(name);
    digits || letter.len() == 1 && letter.bytes().all(|b| b.is_ascii_lowercase())
}

/// Whether `text` has enough words, which take most of it.
fn is_sentence(text: &str) -> bool {
    let words = words(text);
    let letters: usize = words.iter().map(|word| word.chars().count()).sum();
    let written = text.chars().filter(|&c| c != ' ').count();
    words.len() >= SENTENCE && letters as f64 >= written as f64 * WORDED
}

/// The rules of a line that is not a sentence by itself.
fn is_prose(row: &Row, main: &str, above: Option<(&Row, bool)>, layout: &Layout) -> bool {
    let signed = row.text().chars().any(is_math);
    let words = words(main).len();
    let area = row.area();
    if area.x0 > layout.margin + layout.body * AT_MARGIN {
        return !signed && words >= 2;
    }
    let ends_paragraph =
        above.is_some_and(|(above, text)| text && row.y - above.y <= layout.lead * PARAGRAPH_LEAD);
    let fills = area.width() >= layout.width * FILLS && words >= FEW_WORDS;
    !signed || ends_paragraph || starts_with_word(main) || fills
}

/// Whether `text` starts with a word that is not the name of a function.
fn starts_with_word(text: &str) -> bool {
    let letter = |c: char| c.is_alphabetic() && c <= 'ÿ' || c == '’' || c == '\'';
    let end = text.find(|c| !letter(c)).unwrap_or(text.len());
    let long = text[..end].chars().count() >= FIRST_WORD;
    long && !text[end..].starts_with('(')
}

/// Whether `glyph` is a mathematical sign: an operator, an arrow, a Greek
/// letter, a letter of the mathematical alphabets or a piece of a tall
/// bracket. One in a monospaced font is code.
pub fn is_sign(glyph: &Glyph) -> bool {
    !glyph.mono && glyph.text.chars().next().is_some_and(is_math)
}

fn is_math(letter: char) -> bool {
    let within = |ranges: &[RangeInclusive<char>]| ranges.iter().any(|r| r.contains(&letter));
    within(&MATH) && !within(&ANGLES) || is_piece(letter)
}

pub fn is_bracket_piece(glyph: &Glyph) -> bool {
    glyph.text.chars().any(is_piece)
}

fn is_piece(letter: char) -> bool {
    ('\u{f8e0}'..='\u{f8ff}').contains(&letter)
}
