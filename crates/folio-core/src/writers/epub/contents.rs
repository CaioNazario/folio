//! The table of contents of a book and the points its links lead to.

/// Where things are in a book.
#[derive(Default)]
pub struct Contents {
    /// In reading order; empty = one entry per chapter.
    pub toc: Vec<TocItem>,
    /// Sorted by (`chapter`, `before`).
    pub marks: Vec<Mark>,
}

/// An entry of the table of contents.
pub struct TocItem {
    pub label: String,
    /// From 1.
    pub level: u8,
    /// Index in the book's chapters.
    pub chapter: usize,
    /// The id of a [`Mark`] of that chapter.
    pub mark: Option<String>,
}

/// A point of a chapter that links lead to.
pub struct Mark {
    pub chapter: usize,
    /// Index in the chapter's blocks; their number is the chapter's end.
    pub before: usize,
    pub id: String,
}
