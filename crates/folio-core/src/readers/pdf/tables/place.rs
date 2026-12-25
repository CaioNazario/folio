//! Tables put into the content of their page.

use std::collections::{HashMap, HashSet};

use hayro_interpret::kurbo::Rect;

use super::Found;
use crate::readers::pdf::glyphs::{Glyph, PageContent};

/// A table of a page, with its glyphs.
#[derive(Debug)]
pub struct PageTable {
    /// The glyphs of the page drawn before where it goes.
    pub after: usize,
    pub region: Rect,
    pub rows: Vec<Vec<Vec<Glyph>>>,
}

/// The indexes of the glyphs of the cells of `tables`.
fn indexes_of(tables: &[Found]) -> HashSet<usize> {
    let rows = tables.iter().filter_map(|table| table.rows.as_ref());
    rows.flatten().flatten().flatten().copied().collect()
}

/// Takes out of `page` the glyphs at the `wanted` indexes, and those `gone`
/// says go too, each by its index.
fn moved_out(
    page: &mut PageContent,
    wanted: &HashSet<usize>,
    gone: impl Fn(&Glyph) -> bool,
) -> HashMap<usize, Glyph> {
    let mut taken = Vec::new();
    let mut read = 0;
    let glyphs = page.cut_lines(|line| {
        let start = read;
        read += line.glyph_count();
        let goes = |&(at, glyph): &(usize, &Glyph)| wanted.contains(&(start + at)) || gone(glyph);
        let cut = line.glyphs().iter().enumerate().filter(goes);
        let cut: Vec<usize> = cut.map(|(at, _)| at).collect();
        taken.extend(cut.iter().map(|at| start + at));
        cut.into_iter().map(|at| at..at + 1).collect()
    });
    taken.into_iter().zip(glyphs).collect()
}

/// Moves out of `page` the glyphs of each of `tables`, and those `gone` says
/// go too.
pub fn take_out(
    page: &mut PageContent,
    tables: Vec<Found>,
    gone: impl Fn(&Glyph) -> bool,
) -> Vec<PageTable> {
    let mut moved = moved_out(page, &indexes_of(&tables), gone);
    let built = tables.into_iter().filter_map(|t| Some((t.region, t.rows?)));
    built
        .map(|(region, rows)| filled(region, rows, &mut moved))
        .collect()
}

/// The table of `rows` with the glyphs of its cells.
fn filled(
    region: Rect,
    rows: Vec<Vec<Vec<usize>>>,
    moved: &mut HashMap<usize, Glyph>,
) -> PageTable {
    let mut cell = |cell: Vec<usize>| cell.iter().filter_map(|i| moved.remove(i)).collect();
    let rows = rows.into_iter();
    PageTable {
        after: 0,
        region,
        rows: rows
            .map(|row| row.into_iter().map(&mut cell).collect())
            .collect(),
    }
}
