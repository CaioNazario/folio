//! The pieces of the lines of a block, put together.

use super::super::fonts::Style;
use super::super::inlines::{Piece, push};
use super::super::lines::Line;
use super::address::{goes_on, is_address, last_word};
use super::vocabulary::Vocabulary;
use super::words::{cut_of, first_of};

/// The pieces of `lines`, joined by a plain space where one is missing;
/// with a `vocabulary`, the words cut at the end of a line are joined back.
pub fn joined(lines: &[Line], vocabulary: Option<&Vocabulary>) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for line in lines {
        let next = line.pieces();
        let glued = vocabulary.is_some_and(|words| glue(&mut pieces, &next, words));
        if !glued && pieces.last().is_some_and(|last| wants_space(last, &next)) {
            push(&mut pieces, Style::default(), " ");
        }
        for piece in next {
            push(&mut pieces, piece.style, &piece.text);
        }
    }
    pieces
}

/// Glues the `next` line to `pieces` where the end of the line cut a word
/// or an address, and says whether it did.
fn glue(pieces: &mut [Piece], next: &[Piece], vocabulary: &Vocabulary) -> bool {
    let word = last_word(pieces);
    let start: String = next.iter().map(|piece| piece.text.as_str()).collect();
    let rest = start.split(' ').next().unwrap_or_default();
    let code = [pieces.last(), next.first()];
    if goes_on(
        &word,
        rest,
        code.iter().all(|end| end.is_some_and(|p| p.style.code)),
    ) {
        return true;
    }
    // The hyphen of an address is part of it.
    !is_address(&word) && drop_hyphen(pieces, &start, vocabulary)
}

/// Takes the hyphen out of the end of `pieces` when the `next` line goes on
/// with the word it cut, and says whether it did.
fn drop_hyphen(pieces: &mut [Piece], start: &str, vocabulary: &Vocabulary) -> bool {
    // Code is shown as it is drawn.
    let Some(last) = pieces.last_mut().filter(|last| !last.style.code) else {
        return false;
    };
    let Some(p) = cut_of(&last.text) else {
        return false;
    };
    let cut = !vocabulary.keeps_hyphen(p, first_of(start));
    if cut {
        last.text.pop();
    }
    cut
}

/// Whether a space goes between `last` and the `next` line: none after a
/// space, nor after a hyphen, unless it ends code and prose follows.
fn wants_space(last: &Piece, next: &[Piece]) -> bool {
    if last.text.ends_with(' ') {
        return false;
    }
    let code_ends = last.style.code && !next.first().is_some_and(|piece| piece.style.code);
    !last.text.ends_with('-') || code_ends
}
