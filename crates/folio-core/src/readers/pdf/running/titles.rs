//! Which of the running rows say a title of the book, which may be left out
//! everywhere, and which say something else, which stays once.

use std::collections::HashSet;

use super::super::glyphs::PageContent;
use super::super::headings::Headings;
use super::super::lines::lines_of;
use super::super::outline::OutlineEntry;
use super::rows::{Row, text_of};
use super::rules::{keys_of, without_numbers};
use crate::title_keys::Keys;

/// A title of a shorter key counts only as the whole text.
const MIN_ENDING: usize = 3;

/// A title of a longer key, in bytes, is no title.
const MAX_KEY: usize = 4_000;

/// The keys of the titles of a book.
pub struct Titles {
    keys: HashSet<String>,
    longest: usize,
}

impl Titles {
    /// The titles of the outline, of the headings of `pages` that are not
    /// `running` rows and of the book.
    pub fn of(
        pages: &[PageContent],
        headings: &Headings,
        running: &[&Row],
        outline: &[OutlineEntry],
        book: Option<&str>,
    ) -> Self {
        let titles = outline.iter().map(|entry| entry.title.as_str()).chain(book);
        let mut keys: HashSet<String> = titles.flat_map(keys_of).collect();
        add_headings(&mut keys, pages, headings, running);
        keys.retain(|key| key.len() <= MAX_KEY);
        let longest = keys.iter().map(String::len).max().unwrap_or(0);
        Self { keys, longest }
    }

    /// The first of the `running` rows, in page order, that say each text
    /// that is no title.
    pub fn kept_once(&self, running: &[&Row], labels: &[String]) -> HashSet<*const Row> {
        let mut said = HashSet::new();
        let first = |row: &&&Row| {
            let text = unlabelled(&row.text, &labels[row.page]);
            !self.has(&text) && said.insert(without_numbers(&text))
        };
        let kept = running.iter().filter(first);
        kept.map(|row| std::ptr::from_ref(*row)).collect()
    }

    /// Whether `text` says nothing or ends, in whole words, with a title.
    fn has(&self, text: &str) -> bool {
        let words: Vec<&str> = text.split(' ').collect();
        let mut ending = String::new();
        for (start, word) in words.iter().enumerate().rev() {
            ending.insert_str(0, &Keys::of(word).whole);
            if ending.len() > self.longest {
                return false;
            }
            if self.keys.contains(&ending) && (start == 0 || !is_slight(&ending)) {
                return true;
            }
        }
        keys_of(text).is_empty()
    }
}

/// Whether a title of this key is too slight to be told at the end of a
/// longer text.
fn is_slight(key: &str) -> bool {
    key.chars().count() < MIN_ENDING || key.chars().all(char::is_numeric)
}

/// `text` without the `label` that is its first or last word.
fn unlabelled(text: &str, label: &str) -> String {
    let mut words: Vec<&str> = text.split(' ').collect();
    words.pop_if(|word| *word == label);
    if words.first() == Some(&label) {
        words.remove(0);
    }
    words.join(" ")
}

/// Adds the keys of the headings of `pages` that do not run, reading the
/// lines of one page at a time.
fn add_headings(
    keys: &mut HashSet<String>,
    pages: &[PageContent],
    headings: &Headings,
    running: &[&Row],
) {
    let rows = running.iter();
    let runs: HashSet<(usize, u64)> = rows
        .flat_map(|row| row.line_ys.iter().map(|y| (row.page, y.to_bits())))
        .collect();
    for (number, page) in pages.iter().enumerate() {
        let lines = lines_of(page.glyphs.clone()).into_iter();
        let heads = lines.filter(|line| headings.level(line.size()).is_some());
        let stays = heads.filter(|line| !runs.contains(&(number, line.y().to_bits())));
        keys.extend(stays.flat_map(|line| keys_of(&text_of(&line))));
    }
}
