//! The page numbers a book prints, which name its pages when it declares no
//! labels.

use std::collections::BTreeMap;

use super::rows::{Row, Survey};
use super::rules::may_run;

/// Fewer pages than this number nothing.
const MIN_PAGES: usize = 3;

impl Survey {
    /// Names each page by the number it prints, when most numbered rows at
    /// the edges of the pages are the same count of pages away from their
    /// position. Pages before the one numbered 1 keep their position.
    pub fn label_by_printed_numbers(&self, labels: &mut [String]) {
        let Some(offset) = offset_of(&self.edges) else {
            return;
        };
        for (position, label) in (1_i64..).zip(labels) {
            let printed = position.saturating_sub(offset);
            if printed > 0 {
                *label = printed.to_string();
            }
        }
    }
}

/// How far the printed numbers are behind the positions of their pages.
fn offset_of(edges: &[Row]) -> Option<i64> {
    let numbered: Vec<(usize, Vec<i64>)> = edges.iter().filter_map(offsets).collect();
    let mut pages: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (page, offsets) in &numbered {
        for &offset in offsets {
            pages.entry(offset).or_default().push(*page);
        }
    }
    let most = pages.into_iter().max_by_key(|(_, pages)| pages.len());
    let (offset, mut pages) = most.filter(|(_, pages)| pages.len() * 2 > numbered.len())?;
    pages.dedup();
    (pages.len() >= MIN_PAGES).then_some(offset)
}

/// The page of a numbered row and, for each number at its ends, how far it
/// is behind the position of the page.
fn offsets(row: &Row) -> Option<(usize, Vec<i64>)> {
    let ends = [row.text.split(' ').next(), row.text.split(' ').next_back()];
    let numbers = ends.into_iter().flatten().filter_map(number_of);
    let position = i64::try_from(row.page + 1).ok()?;
    let mut offsets: Vec<i64> = numbers.map(|number| position - number).collect();
    offsets.dedup();
    let candidate = may_run(row, "") || number_of(&row.text).is_some();
    (candidate && !offsets.is_empty()).then_some((row.page, offsets))
}

fn number_of(word: &str) -> Option<i64> {
    let number = word.parse::<u32>().ok().filter(|&number| number > 0);
    number.map(i64::from)
}
