//! Web addresses cut at the end of a line, which go on without a space.

use super::super::inlines::Piece;

/// What an address may end a line with and still go on.
const OPEN_ENDS: &[char] = &['/', '-', '_', '.', '=', '&', '?', '%', '#', ':'];
/// What an address holds in its middle, and a word of prose does not.
const INNER_MARKS: &[char] = &['/', '.', '-', '_', '=', '#'];
const PUNCTUATION: &[char] = &[
    '.', ',', ';', ':', '!', '?', ')', ']', '>', '"', '\'', '”', '’',
];

/// The last word of `pieces`, however many of them hold it.
pub fn last_word(pieces: &[Piece]) -> String {
    let mut word = String::new();
    for piece in pieces.iter().rev() {
        let end = piece.text.rsplit(' ').next().unwrap_or_default();
        word.insert_str(0, end);
        if end.len() < piece.text.len() {
            break;
        }
    }
    word
}

/// Whether `word` is an address, or the start of one.
pub fn is_address(word: &str) -> bool {
    let word = word.trim_start_matches(['(', '[', '<', '"', '“']);
    word.contains("://") || word.starts_with("www.")
}

/// Whether the address `word`, at the end of a line, goes on in `rest`, the
/// word that starts the next; `code` says both are set as code.
pub fn goes_on(word: &str, rest: &str, code: bool) -> bool {
    let scheme = matches!(word, "http:" | "https:") && rest.starts_with("//");
    if !scheme && !is_address(word) {
        return false;
    }
    let open = word.ends_with(OPEN_ENDS) || rest.starts_with('/');
    open && (code || has_inner_mark(rest.trim_end_matches(PUNCTUATION)))
}

fn has_inner_mark(word: &str) -> bool {
    let mut inner = word.chars();
    inner.next();
    inner.next_back();
    inner.as_str().contains(INNER_MARKS)
}
