//! EPUB books (spec 14): the package, its chapters and their contents.

mod chapter;
mod commands;
mod css;
mod entities;
mod files;
mod font_scope;
mod fonts;
#[cfg(test)]
mod image_tests;
mod layout;
#[cfg(test)]
mod limit_tests;
mod links;
mod manifest;
mod metadata;
mod package;
mod reading;
mod session;
mod styles;
mod svg;
mod toc;
mod types;

pub(crate) use files::BookFiles;
pub(crate) use fonts::Fonts;
pub use layout::Layout;
pub(crate) use metadata::{CHAPTERS_KEY, read_epub_metadata};
pub(crate) use package::{opf_path, package_part};
pub use reading::{EpubReading, Flow, FontFamily, LineHeight, ReadingStyle, TextWidth};
pub(crate) use session::EpubSessions;
pub use toc::TocEntry;
pub use types::{EpubBook, EpubChapter, EpubChapterInfo};

#[cfg(test)]
pub(crate) mod test_books;
