//! The marks of a chapter, with the ids the file gives them.

use std::collections::{HashMap, HashSet};

use super::{Mark, PageStart};

/// The marks that fall inside one chapter.
pub struct ChapterMarks<'a> {
    /// In the order of the blocks they come before.
    placed: Vec<Placed>,
    /// From the id the caller gave a mark to its id in the file.
    ids: HashMap<&'a str, String>,
    /// In the order of the blocks they come before.
    pages: Vec<PlacedPage>,
}

/// The start of a page where it goes in the chapter.
pub struct PlacedPage {
    pub before: usize,
    /// The id in the file.
    pub id: String,
    pub label: String,
}

/// A mark where it goes in the chapter.
pub struct Placed {
    pub before: usize,
    /// The id in the file.
    pub id: String,
}

impl<'a> ChapterMarks<'a> {
    /// The marks of chapter `chapter`, which has `blocks` blocks, among
    /// `marks`, sorted by chapter and block. A mark out of that order may be
    /// lost; no link leads to a lost one.
    /// The pages of `pages` in the chapter get their ids after the marks.
    pub fn of(marks: &'a [Mark], pages: &[PageStart], chapter: usize, blocks: usize) -> Self {
        let mut found = ChapterMarks {
            placed: Vec::new(),
            ids: HashMap::new(),
            pages: Vec::new(),
        };
        let mut names = Names::default();
        for mark in of_chapter(marks, chapter) {
            found.place(mark, blocks, &mut names);
        }
        for page in pages_of_chapter(pages, chapter) {
            found.place_page(page, blocks, &mut names);
        }
        found
    }

    /// The id in the file of the mark the caller called `name`.
    pub fn id_of(&self, name: &str) -> Option<&str> {
        self.ids.get(name).map(String::as_str)
    }

    /// Every mark, in the order of the blocks.
    pub fn placed(&self) -> &[Placed] {
        &self.placed
    }

    /// Every page, in the order of the blocks.
    pub fn pages(&self) -> &[PlacedPage] {
        &self.pages
    }

    /// Whether a mark or the start of a page goes before the block `index`.
    pub fn parts(&self, index: usize) -> bool {
        let marked = self.placed.iter().any(|mark| mark.before == index);
        marked || self.pages.iter().any(|page| page.before == index)
    }

    fn place_page(&mut self, page: &PageStart, blocks: usize, names: &mut Names) {
        let last = self.pages.last().map_or(0, |placed| placed.before);
        if page.before < last || page.before >= blocks {
            return;
        }
        self.pages.push(PlacedPage {
            before: page.before,
            id: names.unused(ncname(&format!("page-{}", page.label))),
            label: page.label.clone(),
        });
    }

    fn place(&mut self, mark: &'a Mark, blocks: usize, names: &mut Names) {
        let last = self.placed.last().map_or(0, |placed| placed.before);
        if mark.before < last || mark.before > blocks {
            return;
        }
        let id = names.unused(ncname(&mark.id));
        self.ids.entry(&mark.id).or_insert_with(|| id.clone());
        self.placed.push(Placed {
            before: mark.before,
            id,
        });
    }
}

/// The run of `marks` of chapter `chapter`.
fn of_chapter(marks: &[Mark], chapter: usize) -> impl Iterator<Item = &Mark> {
    let start = marks.partition_point(|mark| mark.chapter < chapter);
    let rest = marks.iter().skip(start);
    rest.take_while(move |mark| mark.chapter == chapter)
}

/// The run of `pages` of chapter `chapter`.
fn pages_of_chapter(pages: &[PageStart], chapter: usize) -> impl Iterator<Item = &PageStart> {
    let start = pages.partition_point(|page| page.chapter < chapter);
    let rest = pages.iter().skip(start);
    rest.take_while(move |page| page.chapter == chapter)
}

/// The ids already given in a chapter.
#[derive(Default)]
struct Names {
    used: HashSet<String>,
    /// The last number tried after each repeated id.
    numbers: HashMap<String, usize>,
}

impl Names {
    /// `id`, numbered if a mark of the chapter already has it.
    fn unused(&mut self, id: String) -> String {
        if self.used.insert(id.clone()) {
            return id;
        }
        let number = self.numbers.entry(id.clone()).or_insert(1);
        loop {
            *number += 1;
            let candidate = format!("{id}-{number}");
            if self.used.insert(candidate.clone()) {
                return candidate;
            }
        }
    }
}

/// `name` as an XML NCName, safe in a URL fragment too.
fn ncname(name: &str) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || "_-.".contains(c);
    let id: String = name
        .chars()
        .map(|c| if safe(c) { c } else { '_' })
        .collect();
    if id.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') {
        return id;
    }
    format!("_{id}")
}
