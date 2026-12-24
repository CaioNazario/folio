//! Where each entry of the outline is in the book.

use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use super::index::{Found, Index, Rule};
use crate::model::Block;
use crate::readers::OutlineEntry;
use crate::title_keys::accepted_of_entry;

/// How many pages after its destination a title is still looked for in.
const AHEAD: usize = 2;

/// Where an entry leads.
pub type Place = Found;

/// Where each entry of `outline` leads.
pub fn places(blocks: &[Block], outline: &[OutlineEntry]) -> Vec<Place> {
    let pages = pages(blocks);
    let titles = outline.iter().map(|entry| accepted_of_entry(&entry.title));
    let keys: Vec<Vec<String>> = titles.collect();
    let mut search = Search::of(blocks, &pages, outline, &keys);
    let mut previous = unmatched(0);
    let entries = outline.iter().zip(&keys);
    let places = entries.map(|(entry, keys)| {
        let found = entry
            .page
            .map(|_| search.place(page_of(entry, &pages), &pages, keys));
        previous = found.unwrap_or(unmatched(previous.at));
        previous
    });
    places.collect()
}

/// An entry that leads to `at` with no block of its own.
fn unmatched(at: usize) -> Place {
    Place {
        at,
        titles: 0,
        cited: false,
    }
}

struct Search<'a> {
    index: Index<'a>,
    /// The block after the last title found in each page.
    after: HashMap<usize, usize>,
}

impl<'a> Search<'a> {
    fn of(
        blocks: &[Block],
        pages: &[Range<usize>],
        outline: &[OutlineEntry],
        keys: &'a [Vec<String>],
    ) -> Self {
        let mut index = Index::wanting(keys.iter().flatten());
        let cited = outline.iter().map(|entry| page_of(entry, pages));
        let searched = cited.flat_map(|page| page..pages.len().min(page + AHEAD + 1));
        for page in searched.collect::<BTreeSet<usize>>() {
            let range = pages[page].clone();
            index.add_page(page, range.start, &blocks[range]);
        }
        Search {
            index,
            after: HashMap::new(),
        }
    }

    /// Where an entry of `page` leads: its title or the start of the page.
    fn place(&mut self, page: usize, pages: &[Range<usize>], keys: &[String]) -> Place {
        let found = self.title(page, keys);
        found.unwrap_or(unmatched(pages[page].start))
    }

    /// The title in `page` by any rule; without one, a whole block in one of
    /// the pages ahead, as LaTeX points `Index` a page or two too early.
    fn title(&mut self, page: usize, keys: &[String]) -> Option<Found> {
        let rules = [Rule::Block, Rule::Run, Rule::Start].map(|rule| (page, rule));
        let ahead = (page + 1..=page + AHEAD).map(|page| (page, Rule::Block));
        let mut tries = rules.into_iter().chain(ahead);
        tries.find_map(|(page, rule)| self.title_by(page, rule, keys))
    }

    fn title_by(&mut self, page: usize, rule: Rule, keys: &[String]) -> Option<Found> {
        let from = self.after.get(&page).copied().unwrap_or(0);
        let found = self.index.first(page, rule, keys, from)?;
        self.after.insert(page, found.at + found.titles.max(1));
        Some(found)
    }
}

fn page_of(entry: &OutlineEntry, pages: &[Range<usize>]) -> usize {
    entry.page.unwrap_or(0).min(pages.len() - 1)
}

/// The blocks of each page, without the page break that ends it.
fn pages(blocks: &[Block]) -> Vec<Range<usize>> {
    let mut start = 0;
    let pages = blocks.split(|block| *block == Block::PageBreak);
    let ranges = pages.map(|page| {
        let range = start..start + page.len();
        start = range.end + 1;
        range
    });
    ranges.collect()
}
