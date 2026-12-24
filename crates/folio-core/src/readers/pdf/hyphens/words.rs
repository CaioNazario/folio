//! What a word is: letters, with apostrophes in the middle.

use unicode_normalization::UnicodeNormalization;

/// The most parts of a compound that are counted together, so that a made-up
/// chain of hyphens cannot take all the memory.
const MAX_PARTS: usize = 8;

fn is_word(c: char) -> bool {
    c.is_alphabetic() || is_apostrophe(c)
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’')
}

/// `text` in the form words are read in: `ﬁ` as `fi`, an accent in its
/// letter.
pub fn plain(text: &str) -> String {
    text.nfkc().collect()
}

/// The compounds of `text`: runs of words joined by one hyphen each.
pub fn compounds(text: &str) -> impl Iterator<Item = &str> {
    let chunks = text.split(|c: char| !is_word(c) && c != '-');
    chunks.flat_map(|chunk| chunk.split("--"))
}

/// The words of `compound` and, for two or more of them, how it starts:
/// every form a cut at one of its hyphens may look up.
pub fn forms(compound: &str) -> impl Iterator<Item = String> + '_ {
    let parts = compound
        .split('-')
        .map(|part| part.trim_matches(is_apostrophe));
    let words = parts.clone().filter(|part| !part.is_empty());
    let starts = parts.take(MAX_PARTS).scan(String::new(), |start, part| {
        if !start.is_empty() {
            start.push('-');
        }
        start.push_str(part);
        Some(start.clone())
    });
    words.map(str::to_string).chain(starts.skip(1))
}

/// The compound a hyphen at the end of `text` cuts; a dash, which follows
/// no word, cuts none.
pub fn cut_of(text: &str) -> Option<&str> {
    let text = text.strip_suffix('-')?;
    let start = text.trim_end_matches(|c| is_word(c) || c == '-');
    let cut = text[start.len()..].trim_start_matches(['-', '\'', '’']);
    Some(cut).filter(|cut| !cut.is_empty() && !cut.ends_with('-'))
}

/// The word `text` starts with.
pub fn first_of(text: &str) -> &str {
    let rest = text.trim_start_matches(is_word);
    text[..text.len() - rest.len()].trim_end_matches(is_apostrophe)
}
