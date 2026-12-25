//! The cells of a table read as text.

use std::iter;

use super::PageTable;
use super::marker::starts_item;
use crate::model::{Block, Inline};
use crate::readers::pdf::code::is_code;
use crate::readers::pdf::glyphs::Glyph;
use crate::readers::pdf::hyphens::{Vocabulary, joined};
use crate::readers::pdf::inlines::inlines_of;
use crate::readers::pdf::lines::{Line, lines_of};

/// The block of `table`.
pub fn table_block(table: PageTable, vocabulary: Option<&Vocabulary>) -> Block {
    let row = |row: Vec<Vec<Glyph>>| row.into_iter().map(|c| cell(c, vocabulary)).collect();
    Block::Table {
        rows: table.rows.into_iter().map(row).collect(),
    }
}

/// The text of one cell, read as a paragraph; a line of code or one that
/// starts with a marker goes on a new line.
fn cell(glyphs: Vec<Glyph>, vocabulary: Option<&Vocabulary>) -> Vec<Inline> {
    let mut lines = lines_of(glyphs).into_iter().peekable();
    let mut content = Vec::new();
    while let Some(first) = lines.next() {
        let mut part = vec![first];
        part.extend(iter::from_fn(|| lines.next_if(|line| !breaks(line))));
        let read = inlines_of(joined(&part, vocabulary));
        if !content.is_empty() && !read.is_empty() {
            content.push(Inline::LineBreak);
        }
        content.extend(read);
    }
    content
}

fn breaks(line: &Line) -> bool {
    is_code(line) || starts_item(line)
}
