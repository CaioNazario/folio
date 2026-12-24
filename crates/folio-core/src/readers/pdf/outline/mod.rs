//! The outline of a PDF: its bookmarks, in reading order.

use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::hayro_syntax::object::{Dict, String as PdfString};

use super::text_string;
use destination::Destinations;
use links::Links;

mod destination;
pub(super) mod links;
pub(super) mod names;

#[cfg(test)]
mod tests;

/// Limits against hostile files; what goes past them is ignored.
const MAX_ENTRIES: usize = 10_000;
const MAX_LEVEL: u8 = 32;
const MAX_TITLE_CHARS: usize = 1_000;
/// What is decoded of a title: many entries can share one huge string.
const MAX_TITLE_BYTES: usize = 8 * MAX_TITLE_CHARS;

/// An entry of the outline of a PDF, in reading order.
#[derive(Debug, Clone, PartialEq)]
pub struct OutlineEntry {
    /// Trimmed, inner white space collapsed to one space; never blank.
    pub title: String,
    /// From 1.
    pub level: u8,
    /// From 0; `None` when the destination is missing or broken.
    pub page: Option<usize>,
    /// From the top of the visible page, in the coordinates of the glyphs.
    pub top: Option<f64>,
}

/// The entries of the outline of `pdf`, each before its children.
pub fn outline_of(pdf: &Pdf) -> Vec<OutlineEntry> {
    let Some(catalog) = pdf.xref().get::<Dict<'_>>(pdf.xref().root_id()) else {
        return Vec::new();
    };
    let root = catalog.get::<Dict<'_>>(b"Outlines");
    let mut links = Links::new(pdf.xref());
    let first = root.and_then(|root| followed(&root, b"First", &mut links));
    let destinations = Destinations::new(pdf, &catalog);
    entries_from(first, &destinations, links)
}

/// The entries of `first`, of its siblings and of their children.
fn entries_from<'a>(
    first: Option<Dict<'a>>,
    destinations: &Destinations<'a>,
    mut links: Links<'a>,
) -> Vec<OutlineEntry> {
    let mut pending: Vec<(Dict<'a>, u8)> = first.map(|item| (item, 1)).into_iter().collect();
    let mut entries = Vec::new();
    // Blank entries count too: they are read all the same.
    let mut read = 0;
    while let Some((item, level)) = pending.pop().filter(|_| read < MAX_ENTRIES) {
        read += 1;
        let entry = entry_of(&item, level, destinations);
        // The child goes on top: it is read before the next sibling.
        pending.extend(followed(&item, b"Next", &mut links).map(|next| (next, level)));
        pending.extend(child_of(&item, &entry, &mut links));
        entries.extend(Some(entry).filter(|entry| !entry.title.is_empty()));
    }
    entries
}

/// The first child of `item` and its level: the children of a blank entry,
/// which is left out, take its own.
fn child_of<'a>(
    item: &Dict<'a>,
    entry: &OutlineEntry,
    links: &mut Links<'a>,
) -> Option<(Dict<'a>, u8)> {
    let level = entry.level + u8::from(!entry.title.is_empty());
    let child = followed(item, b"First", links).filter(|_| level <= MAX_LEVEL)?;
    Some((child, level))
}

fn followed<'a>(item: &Dict<'a>, key: &[u8], links: &mut Links<'a>) -> Option<Dict<'a>> {
    links.follow(item.get_raw::<Dict<'a>>(key)?)
}

fn entry_of<'a>(item: &Dict<'a>, level: u8, destinations: &Destinations<'a>) -> OutlineEntry {
    let target = destinations.target_of(item);
    OutlineEntry {
        title: title_of(item),
        level,
        page: target.page,
        top: target.top,
    }
}

fn title_of(item: &Dict<'_>) -> String {
    let title = item.get::<PdfString<'_>>(b"Title");
    let title = title.map_or_else(String::new, |title| {
        text_string::decode(&title[..title.len().min(MAX_TITLE_BYTES)])
    });
    let line = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = line.chars().take(MAX_TITLE_CHARS).collect();
    cut.trim_end().to_string()
}
