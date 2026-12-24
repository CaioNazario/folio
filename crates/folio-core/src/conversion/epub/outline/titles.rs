//! The blocks the outline names become headings of the level of their
//! entries.

use std::collections::{HashMap, HashSet};

use super::find::Place;
use crate::model::{Block, Inline};
use crate::readers::OutlineEntry;

/// The deepest heading level of the model.
const MAX_LEVEL: u8 = 6;

/// The blocks of the book, and where its entries lead in them.
pub struct Retitled {
    pub blocks: Vec<Block>,
    pub places: Vec<usize>,
}

/// `blocks` with the titles of `outline`, found at `places`, made headings.
pub fn retitle(blocks: Vec<Block>, outline: &[OutlineEntry], places: &[Place]) -> Retitled {
    let mut cited = Cited::of(outline, places);
    let mut moved = Vec::with_capacity(blocks.len() + 1);
    let mut rest = blocks.into_iter();
    let mut retitled = Vec::new();
    while let Some(block) = rest.next() {
        let at = moved.len();
        let (block, joined) = match cited.titles.get(&at) {
            Some(title) => titled(block, *title, &mut rest),
            None => (cited.kept(at, block), 1),
        };
        moved.extend(std::iter::repeat_n(retitled.len(), joined));
        retitled.push(block);
    }
    moved.push(retitled.len());
    Retitled {
        places: places.iter().map(|place| moved[place.at]).collect(),
        blocks: retitled,
    }
}

/// What the outline says about each block.
struct Cited {
    /// The level and the number of blocks of the title starting at a block.
    titles: HashMap<usize, (u8, usize)>,
    /// The blocks some entry found.
    found: HashSet<usize>,
    /// The block and level of each entry, the last of the book first.
    ahead: Vec<(usize, u8)>,
    /// The level of the last entry at or before the block being read.
    level: Option<u8>,
}

impl Cited {
    fn of(outline: &[OutlineEntry], places: &[Place]) -> Self {
        let entries = || outline.iter().zip(places);
        let titles = entries().filter(|(_, place)| place.titles > 0);
        let found = places.iter().filter(|place| place.cited);
        let mut ahead: Vec<(usize, u8)> = entries().map(|(e, p)| (p.at, e.level)).collect();
        ahead.sort_by_key(|(at, _)| *at);
        ahead.reverse();
        Cited {
            titles: titles.map(|(e, p)| (p.at, (e.level, p.titles))).collect(),
            found: found.map(|place| place.at).collect(),
            ahead,
            level: None,
        }
    }

    /// `block`, the one at `at`, which is no title: a heading no entry found
    /// goes below the entry before it.
    fn kept(&mut self, at: usize, block: Block) -> Block {
        while let Some((_, level)) = self.ahead.pop_if(|(entry, _)| *entry <= at) {
            self.level = Some(level);
        }
        match (block, self.level) {
            (Block::Heading { level, content }, Some(entry)) if !self.found.contains(&at) => {
                let below = entry.saturating_add(1).min(MAX_LEVEL);
                Block::Heading {
                    level: level.max(below),
                    content,
                }
            }
            (block, _) => block,
        }
    }
}

/// `block`, or the heading it makes with the blocks of its title in `rest`,
/// and how many blocks went into it.
fn titled(
    block: Block,
    (level, titles): (u8, usize),
    rest: &mut impl Iterator<Item = Block>,
) -> (Block, usize) {
    let mut content = content_of(block);
    for next in rest.take(titles - 1) {
        content.push(Inline::Text(" ".to_string()));
        content.extend(content_of(next));
    }
    let level = level.min(MAX_LEVEL);
    let content = without_bold(content);
    (Block::Heading { level, content }, titles)
}

/// The content of a title, which is a heading or a paragraph.
fn content_of(block: Block) -> Vec<Inline> {
    match block {
        Block::Heading { content, .. } | Block::Paragraph(content) => content,
        _ => Vec::new(),
    }
}

/// `content` without the bold that covers all of it, which a heading already
/// is.
fn without_bold(content: Vec<Inline>) -> Vec<Inline> {
    if !content.iter().all(is_bold_or_blank) {
        return content;
    }
    let unwrapped = content.into_iter().flat_map(|inline| match inline {
        Inline::Bold(inner) => inner,
        other => vec![other],
    });
    unwrapped.collect()
}

fn is_bold_or_blank(inline: &Inline) -> bool {
    match inline {
        Inline::Bold(_) => true,
        Inline::Text(text) => text.trim().is_empty(),
        _ => false,
    }
}
