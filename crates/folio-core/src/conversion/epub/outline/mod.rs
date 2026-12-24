//! The chapters and the table of contents of a book with an outline.

mod assemble;
#[cfg(test)]
mod convert_tests;
mod find;
mod index;
mod keys;
#[cfg(test)]
mod tests;
mod titles;

use crate::model::Block;
use crate::readers::OutlineEntry;
use crate::writers::{BookChapter, Contents};

/// Divides `blocks` into the chapters the entries of `outline` open.
pub fn divide(
    blocks: Vec<Block>,
    outline: &[OutlineEntry],
    book_title: &str,
) -> (Vec<BookChapter>, Contents) {
    let places = find::places(&blocks, outline);
    let book = titles::retitle(blocks, outline, &places);
    assemble::assemble(book.blocks, outline, &book.places, book_title)
}
