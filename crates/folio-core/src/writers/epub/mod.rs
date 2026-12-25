//! The EPUB writer: an EPUB 3 reflowable package (spec 08, "PDF → EPUB").

#[cfg(test)]
mod blocks_tests;
mod chapters;
mod contents;
#[cfg(test)]
mod contents_tests;
mod cover;
#[cfg(test)]
mod cover_tests;
mod figures;
#[cfg(test)]
mod figures_tests;
#[cfg(test)]
mod formulas_tests;
mod marks;
mod nav;
mod opf;
mod package;
mod pages;
#[cfg(test)]
mod pages_tests;
mod style;
#[cfg(test)]
mod tests;
mod text;
mod xhtml;

use std::io::{self, Seek, Write};

use uuid::Uuid;

use crate::model::{Block, Metadata};
use chapters::Chapters;
use marks::ChapterMarks;
use opf::Item;
use package::Package;

pub use contents::{Contents, Mark, TocItem};
pub use pages::{PageStart, write_covered_epub, write_paged_epub};

const CONTAINER: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8"?>"#,
    r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">"#,
    r#"<rootfiles><rootfile full-path="EPUB/package.opf" "#,
    r#"media-type="application/oebps-package+xml"/></rootfiles></container>"#,
);

/// What an EPUB is written from.
pub struct Book {
    pub identifier: Uuid,
    /// Never blank: the caller falls back to the file name.
    pub title: String,
    /// BCP 47.
    pub language: String,
    /// In ms UTC, `dcterms:modified`.
    pub modified_at: i64,
    /// Author, subject, keywords and creation date.
    pub metadata: Metadata,
    pub chapters: Vec<BookChapter>,
}

/// A chapter of a [`Book`]: one XHTML file.
pub struct BookChapter {
    pub title: String,
    pub blocks: Vec<Block>,
}

/// Writes `book` as an EPUB into `out`. Each chapter is written and freed
/// before the next; the navigation and the package document, which list
/// them all, come last.
pub fn write_epub(book: Book, out: impl Write + Seek) -> io::Result<()> {
    write_epub_with(book, Contents::default(), out)
}

/// [`write_epub`], with the table of contents and the marks of `contents`.
pub fn write_epub_with(book: Book, contents: Contents, out: impl Write + Seek) -> io::Result<()> {
    write_paged_epub(book, contents, Vec::new(), out)
}

/// Writes the files of the package, one chapter at a time.
fn write_chapters(
    mut book: Book,
    contents: Contents,
    pages: &[PageStart],
    cover: Option<Vec<u8>>,
    out: impl Write + Seek,
) -> io::Result<()> {
    let mut package = Package::new(out)?;
    package.add("META-INF/container.xml", CONTAINER.as_bytes())?;
    package.add("EPUB/style.css", style::CSS.as_bytes())?;
    let mut chapters = Chapters::default();
    chapters.items.extend(cover::write(cover, &mut package)?);
    for (number, chapter) in std::mem::take(&mut book.chapters).into_iter().enumerate() {
        let marks = ChapterMarks::of(&contents.marks, pages, number, chapter.blocks.len());
        chapters.write(chapter, marks, &book.title, &book.language, &mut package)?;
    }
    finish(&book, chapters, &contents, package)
}

/// Writes the navigation and the package document, and closes the package.
fn finish<W: Write + Seek>(
    book: &Book,
    chapters: Chapters,
    contents: &Contents,
    mut package: Package<W>,
) -> io::Result<()> {
    let toc = nav::entries(&contents.toc, &chapters.entries, &chapters.marks);
    let pages = nav::page_list(&chapters.entries, &chapters.marks);
    let nav = nav::document(&book.title, &toc, &pages);
    package.add("EPUB/nav.xhtml", nav.as_bytes())?;
    let mut items = chapters.items;
    items.extend([
        Item::nav(),
        Item::resource("style.css".to_string(), "text/css"),
    ]);
    let opf = opf::package_document(book, &items);
    package.add("EPUB/package.opf", opf.as_bytes())?;
    package.finish()
}
