//! What a title is compared by: its letters and digits, however they were
//! drawn, with or without the number it starts with.

use unicode_normalization::UnicodeNormalization;

/// `text` in NFKC, lowercase, with only its letters and digits.
pub fn key(text: &str) -> String {
    let letters = text.nfkc().flat_map(char::to_lowercase);
    letters.filter(|c| c.is_alphanumeric()).collect()
}

/// The keys of `text` and of what follows its number, each with where in it
/// each word ends: what it begins with, up to the end of a word.
pub fn beginnings(text: &str) -> impl Iterator<Item = (String, Vec<usize>)> {
    let forms = [Some(text), unnumbered(text)];
    forms.into_iter().flatten().map(words)
}

/// The key of `text` and where in it each word ends.
fn words(text: &str) -> (String, Vec<usize>) {
    let mut key = String::new();
    let mut ends = Vec::new();
    for c in text.nfkc().flat_map(char::to_lowercase).chain([' ']) {
        if c.is_alphanumeric() {
            key.push(c);
        } else if ends.last().copied().unwrap_or(0) < key.len() {
            ends.push(key.len());
        }
    }
    (key, ends)
}

/// The keys a title is accepted by: the whole text and the text after its
/// number.
#[derive(Default)]
pub struct Keys {
    pub whole: String,
    /// `None` when the text starts with no number, and empty when it is
    /// nothing but one.
    pub unnumbered: Option<String>,
}

impl Keys {
    pub fn of(text: &str) -> Self {
        let number_alone = is_number(text.trim()).then(String::new);
        Keys {
            whole: key(text),
            unnumbered: unnumbered(text).map(key).or(number_alone),
        }
    }

    /// An empty key matches nothing, so it is left out.
    pub fn accepted(self) -> impl Iterator<Item = String> {
        let keys = [Some(self.whole), self.unnumbered];
        keys.into_iter().flatten().filter(|key| !key.is_empty())
    }
}

/// The keys of the title of an entry, which also answers to what follows its
/// first `:`, as in `Chapter 1: Clean Code`.
pub fn accepted_of_entry(title: &str) -> Vec<String> {
    let after_colon = title.split_once(':').map(|(_, rest)| key(rest));
    let mut keys: Vec<String> = Keys::of(title).accepted().collect();
    keys.extend(after_colon.filter(|key| !key.is_empty()));
    keys
}

/// What follows the number `text` starts with, such as `1.1`, `A.2`, `IV.`
/// or `§3`.
fn unnumbered(text: &str) -> Option<&str> {
    let (first, rest) = text.trim_start().split_once(char::is_whitespace)?;
    is_number(first).then_some(rest)
}

fn is_number(word: &str) -> bool {
    let word = word.trim_start_matches('§');
    let number = word.trim_end_matches('.');
    let dotted = number.len() < word.len();
    let mut parts = number.split('.');
    let first = parts.next().unwrap_or_default();
    let rest: Vec<&str> = parts.collect();
    let lettered = dotted || !rest.is_empty();
    rest.iter().all(|part| is_digits(part)) && is_first_part(first, dotted, lettered)
}

/// Digits, the letter of an appendix (`A.` or `A.2`) or a roman numeral with
/// its dot, which tells it apart from a word.
fn is_first_part(part: &str, dotted: bool, lettered: bool) -> bool {
    let letter = part.len() == 1 && part.bytes().all(|c| c.is_ascii_uppercase());
    let roman = !part.is_empty() && part.chars().all(|c| "IVXLCDM".contains(c));
    is_digits(part) || (letter && lettered) || (roman && dotted)
}

fn is_digits(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|c| c.is_ascii_digit())
}
