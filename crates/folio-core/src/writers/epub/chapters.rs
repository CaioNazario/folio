//! The chapters of the book, each written to the package and dropped before
//! the next is taken.

use std::io::{self, Seek, Write};

use super::marks::ChapterMarks;
use super::opf::Item;
use super::package::Package;
use super::{BookChapter, nav, xhtml};

/// What the chapters written so far leave for the manifest and the table of
/// contents.
#[derive(Default)]
pub struct Chapters<'a> {
    pub items: Vec<Item>,
    pub entries: Vec<nav::Entry>,
    pub marks: Vec<ChapterMarks<'a>>,
    images: usize,
}

impl<'a> Chapters<'a> {
    /// Writes `chapter`, after its images. One without a title is named
    /// after the book.
    pub fn write<W: Write + Seek>(
        &mut self,
        mut chapter: BookChapter,
        marks: ChapterMarks<'a>,
        book_title: &str,
        language: &str,
        package: &mut Package<W>,
    ) -> io::Result<()> {
        if chapter.title.trim().is_empty() {
            chapter.title = book_title.to_string();
        }
        let href = self.enter(&chapter.title);
        let (xhtml, images) = xhtml::document(chapter, &marks, language, self.images);
        self.marks.push(marks);
        self.write_images(images, package)?;
        package.add(&format!("EPUB/{href}"), xhtml.as_bytes())?;
        self.items.push(Item::chapter(href));
        Ok(())
    }

    /// Lists the next chapter in the table of contents; returns its file.
    fn enter(&mut self, title: &str) -> String {
        let href = format!("chapter-{:03}.xhtml", self.entries.len() + 1);
        self.entries.push(nav::Entry {
            href: Some(href.clone()),
            label: title.to_string(),
            level: 1,
        });
        href
    }

    fn write_images<W: Write + Seek>(
        &mut self,
        images: Vec<xhtml::Image>,
        package: &mut Package<W>,
    ) -> io::Result<()> {
        for image in images {
            package.add(&format!("EPUB/{}", image.href), &image.bytes)?;
            self.images += 1;
            let item = Item::resource(image.href, image.media_type);
            self.items.push(item);
        }
        Ok(())
    }
}
