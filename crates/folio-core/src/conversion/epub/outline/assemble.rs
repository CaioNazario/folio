//! The chapters and the table of contents, from where each entry is.

use crate::model::Block;
use crate::readers::OutlineEntry;
use crate::writers::{BookChapter, Contents, Mark, TocItem};

/// Where a chapter opens in the book.
struct Opening {
    at: usize,
    title: String,
}

/// The chapters of `blocks` and the table of contents of `outline`, whose
/// entries lead to `places`.
pub fn assemble(
    blocks: Vec<Block>,
    outline: &[OutlineEntry],
    places: &[usize],
    book_title: &str,
) -> (Vec<BookChapter>, Contents) {
    let mut openings = openings(outline, places);
    add_preface(&mut openings, &blocks, book_title);
    let contents = contents_of(outline, places, &openings);
    (chapters_at(blocks, openings), contents)
}

/// The places the entries of the first level the outline has open a chapter
/// at, in the order of the book; two at one place open one chapter.
fn openings(outline: &[OutlineEntry], places: &[usize]) -> Vec<Opening> {
    let top = outline.iter().map(|entry| entry.level).min();
    let entries = outline.iter().zip(places);
    let first = entries.filter(|(entry, _)| Some(entry.level) == top);
    let opening = first.map(|(entry, place)| Opening {
        at: *place,
        title: entry.title.clone(),
    });
    let mut openings: Vec<Opening> = opening.collect();
    openings.sort_by_key(|opening| opening.at);
    openings.dedup_by_key(|opening| opening.at);
    openings
}

/// Opens the chapter of what comes before the first entry, named after the
/// book. With nothing but page breaks there, the first chapter takes them.
fn add_preface(openings: &mut Vec<Opening>, blocks: &[Block], book_title: &str) {
    let first = openings.first().map_or(blocks.len(), |opening| opening.at);
    let mut before = blocks[..first].iter();
    if before.all(|block| *block == Block::PageBreak) {
        if let Some(opening) = openings.first_mut() {
            opening.at = 0;
        }
        return;
    }
    let title = book_title.to_string();
    openings.insert(0, Opening { at: 0, title });
}

fn chapters_at(mut rest: Vec<Block>, openings: Vec<Opening>) -> Vec<BookChapter> {
    let mut chapters = Vec::new();
    for opening in openings.into_iter().rev() {
        let blocks = rest.split_off(opening.at);
        let title = opening.title;
        chapters.push(BookChapter { title, blocks });
    }
    chapters.reverse();
    chapters
}

fn contents_of(outline: &[OutlineEntry], places: &[usize], openings: &[Opening]) -> Contents {
    let mut contents = Contents::default();
    for (i, (entry, at)) in outline.iter().zip(places).enumerate() {
        let (chapter, before) = within(*at, openings);
        // The entry that opens its chapter leads to the file, with no mark.
        let id = (before > 0).then(|| format!("toc-{i}"));
        let mark = |id| Mark {
            chapter,
            before,
            id,
        };
        contents.marks.extend(id.clone().map(mark));
        contents.toc.push(TocItem {
            label: entry.title.clone(),
            level: entry.level,
            chapter,
            mark: id,
        });
    }
    contents.marks.sort_by_key(|m| (m.chapter, m.before));
    contents
}

/// The chapter the block `at` is in, and how many of its blocks come before.
fn within(at: usize, openings: &[Opening]) -> (usize, usize) {
    let opened = openings.partition_point(|opening| opening.at <= at);
    let chapter = opened.saturating_sub(1);
    let start = openings.get(chapter).map_or(0, |opening| opening.at);
    (chapter, at.saturating_sub(start))
}
