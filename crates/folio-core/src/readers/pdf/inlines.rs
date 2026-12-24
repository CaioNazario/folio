//! Styled text turned into the inlines of the document model.

use super::fonts::Style;
use crate::model::Inline;

/// Text in one style.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub style: Style,
    pub text: String,
}

/// Appends `text` in `style` to `pieces`, joining it to the last piece
/// when the style is the same. A space is never code by itself.
pub fn push(pieces: &mut Vec<Piece>, style: Style, text: &str) {
    let style = Style {
        code: style.code && !text.trim().is_empty(),
        ..style
    };
    match pieces.last_mut() {
        Some(last) if last.style == style => last.text.push_str(text),
        _ => pieces.push(Piece {
            style,
            text: text.to_string(),
        }),
    }
}

/// `pieces` without bold when all their text is bold, as in a heading
/// set in a bold font.
pub fn unbold_whole(pieces: Vec<Piece>) -> Vec<Piece> {
    clear_whole(pieces, |style| &mut style.bold)
}

/// `pieces` without code when all their text is code, as in a heading set
/// in a monospaced font.
pub fn uncode_whole(pieces: Vec<Piece>) -> Vec<Piece> {
    clear_whole(pieces, |style| &mut style.code)
}

/// `pieces` with `flag` cleared when all their text has it; spaces do not
/// count.
fn clear_whole(pieces: Vec<Piece>, flag: fn(&mut Style) -> &mut bool) -> Vec<Piece> {
    let whole = pieces
        .iter()
        .all(|piece| *flag(&mut { piece.style }) || piece.text.trim().is_empty());
    if !whole {
        return pieces;
    }
    let mut plain = Vec::new();
    for mut piece in pieces {
        *flag(&mut piece.style) = false;
        push(&mut plain, piece.style, &piece.text);
    }
    plain
}

/// The inlines of `pieces`, emphasized as their style says.
pub fn inlines_of(pieces: Vec<Piece>) -> Vec<Inline> {
    let pieces = join_code(pieces);
    pieces
        .chunk_by(|a, b| emphasis(a) == emphasis(b))
        .flat_map(emphasized)
        .collect()
}

/// `pieces` with each space between two runs of code in the same emphasis
/// inside one code.
fn join_code(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut joined: Vec<Piece> = Vec::new();
    for piece in pieces {
        match joined.as_mut_slice() {
            [.., code, space] if is_code_gap(code, space, &piece) => {
                code.text.push_str(&space.text);
                code.text.push_str(&piece.text);
                joined.pop();
            }
            _ => joined.push(piece),
        }
    }
    joined
}

fn is_code_gap(before: &Piece, space: &Piece, after: &Piece) -> bool {
    before.style.code && before.style == after.style && space.text.trim().is_empty()
}

fn emphasis(piece: &Piece) -> (bool, bool) {
    (piece.style.bold, piece.style.italic)
}

/// The inlines of `pieces`, which share one emphasis, inside it.
fn emphasized(pieces: &[Piece]) -> Vec<Inline> {
    let mut inlines: Vec<Inline> = pieces.iter().map(inline_of).collect();
    let (bold, italic) = emphasis(&pieces[0]);
    if italic {
        inlines = vec![Inline::Italic(inlines)];
    }
    if bold {
        inlines = vec![Inline::Bold(inlines)];
    }
    inlines
}

fn inline_of(piece: &Piece) -> Inline {
    if piece.style.code {
        return Inline::Code(piece.text.clone());
    }
    Inline::Text(piece.text.clone())
}

#[cfg(test)]
mod tests;
