//! Which pages have rows at the height of each row.

use std::collections::BTreeMap;

use super::rows::{Row, SAME_HEIGHT};

/// The pages of the rows of a window, each with how many of them it has.
pub type Pages = BTreeMap<usize, usize>;

/// The `rows` that `keeps` picks, given the pages of those level with each.
pub fn level<'r>(rows: &[&'r Row], keeps: impl Fn(&Row, &Pages) -> bool) -> Vec<&'r Row> {
    let mut by_height = rows.to_vec();
    by_height.sort_by(|a, b| a.y.total_cmp(&b.y));
    let (mut pages, mut low, mut high) = (Pages::new(), 0, 0);
    let mut kept = Vec::new();
    for &row in &by_height {
        while high < by_height.len() && by_height[high].y - row.y <= SAME_HEIGHT {
            *pages.entry(by_height[high].page).or_default() += 1;
            high += 1;
        }
        while row.y - by_height[low].y > SAME_HEIGHT {
            leave(&mut pages, by_height[low].page);
            low += 1;
        }
        kept.extend(keeps(row, &pages).then_some(row));
    }
    kept
}

fn leave(pages: &mut Pages, page: usize) {
    let Some(rows) = pages.get_mut(&page) else {
        return;
    };
    *rows -= 1;
    if *rows == 0 {
        pages.remove(&page);
    }
}
