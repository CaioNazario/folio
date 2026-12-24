//! The navigation document: the table of contents, nested by level.

use super::TocItem;
use super::marks::ChapterMarks;
use super::text::xml;

/// An entry of the table of contents.
#[derive(Clone)]
pub struct Entry {
    /// `None` for an entry of a chapter the book does not have: it is not
    /// listed, and what is under it goes up.
    pub href: Option<String>,
    pub label: String,
    /// From 1.
    pub level: u8,
}

/// The entries of `toc`, which lead into `chapters`, the book's chapters in
/// order; a `toc` that leads nowhere, such as an empty one, lists the
/// chapters themselves.
pub fn entries(toc: &[TocItem], chapters: &[Entry], marks: &[ChapterMarks]) -> Vec<Entry> {
    let listed: Vec<Entry> = toc
        .iter()
        .map(|item| entry(item, chapters, marks))
        .collect();
    if listed.iter().all(|entry| entry.href.is_none()) {
        return chapters.to_vec();
    }
    listed
}

fn entry(item: &TocItem, chapters: &[Entry], marks: &[ChapterMarks]) -> Entry {
    let Some(chapter) = chapters.get(item.chapter) else {
        return Entry {
            href: None,
            label: String::new(),
            level: item.level,
        };
    };
    let label = Some(&item.label).filter(|label| !label.trim().is_empty());
    Entry {
        href: href(item, chapter, marks),
        label: label.unwrap_or(&chapter.label).clone(),
        level: item.level,
    }
}

/// The file of `chapter`, at the mark of `item` if the chapter has it.
fn href(item: &TocItem, chapter: &Entry, marks: &[ChapterMarks]) -> Option<String> {
    let file = chapter.href.as_deref()?;
    let mark = item.mark.as_deref();
    let id = mark.and_then(|name| marks.get(item.chapter)?.id_of(name));
    let fragment = id.map(|id| format!("#{id}")).unwrap_or_default();
    Some(format!("{file}{fragment}"))
}

/// The list of the pages of the original, empty without pages.
pub fn page_list(chapters: &[Entry], marks: &[ChapterMarks]) -> String {
    let chapters = chapters.iter().zip(marks);
    let items: String = chapters
        .flat_map(|(chapter, marks)| page_items(chapter, marks))
        .collect();
    if items.is_empty() {
        return items;
    }
    format!(r#"<nav epub:type="page-list" hidden="hidden"><ol>{items}</ol></nav>"#)
}

fn page_items<'a>(
    chapter: &'a Entry,
    marks: &'a ChapterMarks,
) -> impl Iterator<Item = String> + 'a {
    let file = chapter.href.as_deref().unwrap_or_default();
    marks.pages().iter().map(move |page| {
        let (id, label) = (&page.id, xml(&page.label));
        format!(r#"<li><a href="{file}#{id}">{label}</a></li>"#)
    })
}

/// The XHTML of `nav.xhtml`, titled after the book.
pub fn document(title: &str, entries: &[Entry], pages: &str) -> String {
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">"#,
            r#"<head><title>{}</title></head><body><nav epub:type="toc"><ol>{}</ol></nav>{}</body></html>"#,
        ),
        xml(title),
        List::of(entries),
        pages
    )
}

/// The most levels the list nests; a deeper entry stays at the last one.
const MAX_DEPTH: usize = 32;

/// The `<li>`s of the list being written. It keeps its own stack of the open
/// entries, so no depth of nesting recurses.
#[derive(Default)]
struct List {
    out: String,
    open: Vec<Open>,
}

/// An entry that may still get children.
struct Open {
    level: u8,
    /// Its `<li>` is written and still open.
    listed: bool,
    /// It already holds the `<ol>` of its children.
    has_children: bool,
}

impl List {
    fn of(entries: &[Entry]) -> String {
        let mut list = List::default();
        for entry in entries {
            list.add(entry);
        }
        list.close_down_to(0);
        list.out
    }

    /// Writes `entry` under the closest open one of a lower level.
    fn add(&mut self, entry: &Entry) {
        self.close_down_to(entry.level);
        if let Some(href) = &entry.href {
            self.leave_room();
            self.enter_parent();
            let link = format!(r#"<li><a href="{href}">{}</a>"#, xml(&entry.label));
            self.out.push_str(&link);
        }
        self.open.push(Open {
            level: entry.level,
            listed: entry.href.is_some(),
            has_children: false,
        });
    }

    /// Closes the open entries of `level` or deeper.
    fn close_down_to(&mut self, level: u8) {
        while self.open.last().is_some_and(|open| open.level >= level) {
            self.close();
        }
    }

    /// Closes the deepest entries while another one would pass `MAX_DEPTH`.
    fn leave_room(&mut self) {
        while self.open.iter().filter(|open| open.listed).count() >= MAX_DEPTH {
            self.close();
        }
    }

    fn close(&mut self) {
        let Some(open) = self.open.pop().filter(|open| open.listed) else {
            return;
        };
        if open.has_children {
            self.out.push_str("</ol>");
        }
        self.out.push_str("</li>");
    }

    /// Opens the `<ol>` of the entry about to get its first child.
    fn enter_parent(&mut self) {
        let Some(parent) = self.open.iter_mut().rev().find(|open| open.listed) else {
            return;
        };
        if !parent.has_children {
            parent.has_children = true;
            self.out.push_str("<ol>");
        }
    }
}
