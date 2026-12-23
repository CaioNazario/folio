//! EPUB books (spec 14): the package, its chapters and their contents.

mod chapter;
mod commands;
mod cover;
mod css;
mod entities;
mod files;
mod font_scope;
mod fonts;
mod layout;
mod links;
mod metadata;
mod package;
mod reading;
mod session;
mod styles;
mod svg;
mod toc;
mod types;

pub(crate) use cover::cover_image;
pub use layout::Layout;
pub(crate) use metadata::read_epub_metadata;
pub use reading::{EpubReading, Flow, FontFamily, LineHeight, ReadingStyle, TextWidth};
pub(crate) use session::EpubSessions;
pub use toc::TocEntry;
pub use types::{EpubBook, EpubChapter, EpubChapterInfo};

#[cfg(test)]
pub(crate) mod test_books;
