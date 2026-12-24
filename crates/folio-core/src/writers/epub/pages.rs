//! The pages of the original: where each one starts in the book.

use std::io::{self, Seek, Write};

use super::{Book, Contents, write_chapters};

/// The start of a page of the original.
pub struct PageStart {
    pub label: String,
    /// Index in the book's chapters.
    pub chapter: usize,
    /// Index in the chapter's blocks.
    pub before: usize,
}

/// [`super::write_epub_with`], marking where each of `pages`, sorted by
/// chapter and block, starts.
pub fn write_paged_epub(
    book: Book,
    contents: Contents,
    pages: Vec<PageStart>,
    out: impl Write + Seek,
) -> io::Result<()> {
    write_chapters(book, contents, &pages, out)
}
