//! Which of the highest and lowest rows of the pages are running heads or
//! feet.

use std::collections::{BTreeSet, HashMap, HashSet};

use super::super::outline::OutlineEntry;
use super::levels::{Pages, level};
use super::rows::Row;
use crate::title_keys::{Keys, accepted_of_entry};

/// Fewer pages than this repeat nothing.
const MIN_PAGES: usize = 3;

/// The length of the run of pages a repeated row is looked for in.
const PAGES_IN_A_ROW: usize = 5;

/// This many dots in a row lead to the page of a printed contents line.
const DOT_LEADER: usize = 4;

/// A title this many pages after the one its entry points to may still be
/// the section's own: some programs point a page or two early.
const AFTER_ITS_ENTRY: usize = 2;

/// The pages each title of the outline points to, by its keys.
struct Entries(HashMap<String, BTreeSet<usize>>);

impl Entries {
    fn of(outline: &[OutlineEntry]) -> Self {
        let mut pages: HashMap<String, BTreeSet<usize>> = HashMap::new();
        for entry in outline {
            for key in accepted_of_entry(&entry.title) {
                pages.entry(key).or_default().extend(entry.page);
            }
        }
        Self(pages)
    }

    /// Whether `row` says a title whose section was opened before, and none
    /// that opens on its page or right before it.
    fn is_section_title(&self, row: &Row) -> bool {
        let keys = keys_of(&row.text);
        let named: Vec<_> = keys.iter().filter_map(|key| self.0.get(key)).collect();
        let near = row.page.saturating_sub(AFTER_ITS_ENTRY)..=row.page;
        let earlier = named
            .iter()
            .any(|pages| pages.range(..row.page).next().is_some());
        let opened = !named.is_empty() && (earlier || row.again);
        opened
            && !named
                .iter()
                .any(|pages| pages.range(near.clone()).next().is_some())
    }
}

/// The rows of `edges` that are running heads or feet, in their order.
pub fn running<'r>(edges: &'r [Row], labels: &[String], outline: &[OutlineEntry]) -> Vec<&'r Row> {
    let may = |row: &&Row| may_run(row, &labels[row.page]);
    let edges: Vec<&Row> = edges.iter().filter(may).collect();
    let entries = Entries::of(outline);
    let mut found = repeated_level(&edges, |row| has_label(row, &labels[row.page]));
    found.extend(repeated_level(&edges, |row| entries.is_section_title(row)));
    found.extend(repeated_in_a_row(&edges));
    let found: HashSet<*const Row> = found.into_iter().map(std::ptr::from_ref).collect();
    let is_found = |row: &&Row| found.contains(&std::ptr::from_ref(*row));
    edges.into_iter().filter(is_found).collect()
}

/// Whether `row` is of a kind a running head may be: a printed contents
/// line and a line of symbols never are, and code only when it is just the
/// `label` of its page.
pub fn may_run(row: &Row, label: &str) -> bool {
    let written = row.text.chars().any(char::is_alphanumeric);
    let code = row.code && row.text != label;
    written && !code && !has_dot_leader(&row.text)
}

/// The keys of `text`, with and without its section number.
pub fn keys_of(text: &str) -> Vec<String> {
    let Keys { whole, unnumbered } = Keys::of(text);
    let keys = [Some(whole), unnumbered].into_iter().flatten();
    keys.filter(|key| !key.is_empty()).collect()
}

pub fn shares(keys: &[String], others: &[String]) -> bool {
    keys.iter().any(|key| others.contains(key))
}

/// Whether `text` has a row of dots, spaced or not.
pub fn has_dot_leader(text: &str) -> bool {
    let mut dots = 0;
    text.chars().filter(|c| !c.is_whitespace()).any(|c| {
        dots = if c == '.' { dots + 1 } else { 0 };
        dots == DOT_LEADER
    })
}

/// The rows written again, but for their numbers, at their height on enough
/// of a few pages in a row.
fn repeated_in_a_row<'r>(edges: &[&'r Row]) -> Vec<&'r Row> {
    let mut same: HashMap<String, Vec<&Row>> = HashMap::new();
    for &row in edges {
        same.entry(without_numbers(&row.text))
            .or_default()
            .push(row);
    }
    let close = |rows: &Vec<&'r Row>| level(rows, is_close_to_others);
    same.values().flat_map(close).collect()
}

/// Whether some run of pages that has the page of `row` has enough of the
/// pages level with it.
fn is_close_to_others(row: &Row, pages: &Pages) -> bool {
    let first = row.page.saturating_sub(PAGES_IN_A_ROW - 1);
    let mut runs = (first..=row.page).map(|start| start..start + PAGES_IN_A_ROW);
    runs.any(|run| pages.range(run).count() >= MIN_PAGES)
}

/// `text` with each run of digits as one `#`.
pub fn without_numbers(text: &str) -> String {
    let mut masked = String::new();
    for c in text.chars() {
        let c = if c.is_numeric() { '#' } else { c };
        if c != '#' || !masked.ends_with('#') {
            masked.push(c);
        }
    }
    masked
}

/// The rows that `is_one` picks, when enough of them are at their height.
fn repeated_level<'r>(edges: &[&'r Row], is_one: impl Fn(&Row) -> bool) -> Vec<&'r Row> {
    let picked: Vec<&Row> = edges.iter().copied().filter(|row| is_one(row)).collect();
    level(&picked, |_, pages| pages.len() >= MIN_PAGES)
}

/// Whether the first or the last word of `row` is `label`.
fn has_label(row: &Row, label: &str) -> bool {
    let mut words = row.text.split(' ');
    let first = words.next();
    first == Some(label) || words.next_back() == Some(label)
}
