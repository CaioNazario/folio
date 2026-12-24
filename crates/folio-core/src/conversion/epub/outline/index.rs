//! The titles of the pages the outline cites, by the keys that find them.

use std::collections::{HashMap, HashSet, VecDeque};

use super::super::book::plain;
use crate::model::Block;
use crate::title_keys::{Keys, beginnings};

/// The most blocks a split title is made of.
const LONGEST_RUN: usize = 3;

/// The rules that find a title, in the order they are tried.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rule {
    /// One block has the key.
    Block,
    /// Two or three blocks in a row have the key together.
    Run,
    /// A block begins with the key, and is left as it is.
    Start,
}

/// Where a list of found titles is kept: the page, the rule, whether the
/// title has a heading in it and the number of the key.
type Slot = (usize, Rule, bool, usize);

/// The blocks a title is: `titles` of them, from `at`, or none when the block
/// at `at` only begins with it.
#[derive(Clone, Copy)]
pub struct Found {
    pub at: usize,
    pub titles: usize,
    /// Whether a block answered to the entry.
    pub cited: bool,
}

/// Where each wanted key is in each page, in the order of the book.
pub struct Index<'a> {
    /// A number for each wanted key.
    wanted: HashMap<&'a str, usize>,
    longest: usize,
    /// The lengths of the wanted keys.
    lengths: HashSet<usize>,
    found: HashMap<Slot, VecDeque<Found>>,
}

impl<'a> Index<'a> {
    pub fn wanting(keys: impl Iterator<Item = &'a String>) -> Self {
        let numbered = keys.enumerate().map(|(i, key)| (key.as_str(), i));
        let wanted: HashMap<&str, usize> = numbered.collect();
        Index {
            longest: wanted.keys().map(|key| key.len()).max().unwrap_or(0),
            lengths: wanted.keys().map(|key| key.len()).collect(),
            wanted,
            found: HashMap::new(),
        }
    }

    /// Indexes the `blocks` of `page`, which start at `start` in the book.
    pub fn add_page(&mut self, page: usize, start: usize, blocks: &[Block]) {
        let titles: Vec<Option<Title>> = blocks.iter().map(title_of).collect();
        for i in 0..titles.len() {
            self.add_block(page, start + i, titles[i].as_ref());
            self.add_runs(page, start + i, &titles[i..]);
            self.add_beginnings(page, start + i, titles[i].as_ref());
        }
    }

    /// The first title `rule` finds in `page` for any of `keys`, at `from`
    /// or after it, among the headings before the other blocks.
    pub fn first(
        &mut self,
        page: usize,
        rule: Rule,
        keys: &[String],
        from: usize,
    ) -> Option<Found> {
        let mut tiers = [true, false].into_iter();
        tiers.find_map(|heading| {
            let slots = keys.iter().filter_map(|key| {
                let key = *self.wanted.get(key.as_str())?;
                Some((page, rule, heading, key))
            });
            let firsts = slots.filter_map(|slot| first_from(self.found.get_mut(&slot)?, from));
            firsts.min_by_key(|found| (found.at, usize::MAX - found.titles))
        })
    }

    fn add_block(&mut self, page: usize, at: usize, title: Option<&Title>) {
        let Some(title) = title else { return };
        let found = Found {
            at,
            titles: 1,
            cited: true,
        };
        self.add_keys(page, Rule::Block, title.heading, found, &title.keys);
    }

    fn add_beginnings(&mut self, page: usize, at: usize, title: Option<&Title>) {
        let Some(title) = title else { return };
        let found = Found {
            at,
            titles: 0,
            cited: true,
        };
        for (key, ends) in beginnings(&title.text) {
            self.add_prefixes((page, Rule::Start, title.heading), &key, ends, found);
        }
    }

    /// Only the prefixes as long as a wanted key are looked up, so a long
    /// paragraph costs no more than its words.
    fn add_prefixes(
        &mut self,
        slot: (usize, Rule, bool),
        key: &str,
        ends: Vec<usize>,
        found: Found,
    ) {
        let longest = self.longest;
        let ends = ends.into_iter().take_while(|end| *end <= longest);
        for end in ends {
            if self.lengths.contains(&end) {
                self.add(slot, &key[..end], found);
            }
        }
    }

    /// The runs of blocks starting at the first of `titles`.
    fn add_runs(&mut self, page: usize, at: usize, titles: &[Option<Title>]) {
        let run = titles.iter().take(LONGEST_RUN).map_while(Option::as_ref);
        let mut joined = Keys::default();
        let mut heading = false;
        for (i, title) in run.take_while(|t| !t.keys.whole.is_empty()).enumerate() {
            if joined.whole.len() > self.longest {
                return;
            }
            join(&mut joined, &title.keys, i);
            heading |= title.heading;
            if i > 0 {
                let found = Found {
                    at,
                    titles: i + 1,
                    cited: true,
                };
                self.add_keys(page, Rule::Run, heading, found, &joined);
            }
        }
    }

    fn add_keys(&mut self, page: usize, rule: Rule, heading: bool, found: Found, keys: &Keys) {
        self.add((page, rule, heading), &keys.whole, found);
        if let Some(short) = &keys.unnumbered {
            self.add((page, rule, heading), short, found);
        }
    }

    fn add(&mut self, (page, rule, heading): (usize, Rule, bool), key: &str, found: Found) {
        let Some(&key) = self.wanted.get(key) else {
            return;
        };
        let list = self.found.entry((page, rule, heading, key)).or_default();
        list.push_back(found);
    }
}

/// The first of `list` at `from` or after it, forgetting the ones before,
/// which no later search reaches.
fn first_from(list: &mut VecDeque<Found>, from: usize) -> Option<Found> {
    while list.front().is_some_and(|found| found.at < from) {
        list.pop_front();
    }
    list.front().copied()
}

/// Appends the `i`th block of a run to `joined`.
fn join(joined: &mut Keys, title: &Keys, i: usize) {
    if i == 0 {
        joined.unnumbered = title.unnumbered.clone();
    } else if let Some(short) = &mut joined.unnumbered {
        short.push_str(&title.whole);
    }
    joined.whole.push_str(&title.whole);
}

/// A block that may be a title.
struct Title {
    heading: bool,
    text: String,
    keys: Keys,
}

fn title_of(block: &Block) -> Option<Title> {
    let (heading, content) = match block {
        Block::Heading { content, .. } => (true, content),
        Block::Paragraph(content) => (false, content),
        _ => return None,
    };
    let text = plain(content);
    let keys = Keys::of(&text);
    Some(Title {
        heading,
        text,
        keys,
    })
}
