//! The rows of a table that are not all told apart by rules.

use super::Page;
use super::rows::{Row, filled, shows};
use crate::readers::pdf::figures::measures::most_common;
use crate::readers::pdf::figures::runs::is_shown;

/// A table with no drawn divider and this many bands, at most, rules only its
/// header.
const FEW: usize = 3;
/// A glyph smaller than this share of the common size is a superscript or a
/// subscript, and baselines this share of it apart are two lines.
const SMALL: f64 = 0.85;
const NEW_LINE: f64 = 0.5;

/// The `rows` of a table ruled only at its header, each line with its first
/// cell starting a row and the others going on it; `None` when some line has
/// only that cell.
pub fn by_lines(page: &Page<'_>, rows: &[Row]) -> Option<Vec<Row>> {
    let mut out: Vec<Row> = Vec::new();
    for row in rows {
        let lines = whole_lines(page, row);
        let starts = |line: &&Row| shows(page, &line[0]);
        let lone = lines
            .iter()
            .filter(starts)
            .any(|line| filled(page, line) < 2);
        if lone || lines.first().is_none_or(|line| filled(page, line) < 2) {
            return None;
        }
        for line in lines {
            match out.last_mut() {
                Some(last) if !shows(page, &line[0]) => go_on(last, line),
                _ => out.push(line),
            }
        }
    }
    Some(out)
}

/// The `rows` of a table ruled only by its columns: with few bands, the one
/// with three lines or more, or the body under a header with two or more,
/// gives a row for each line that fills its cells.
pub fn by_full_lines(page: &Page<'_>, mut rows: Vec<Row>) -> Vec<Row> {
    if rows.len() > FEW {
        return rows;
    }
    let lines: Vec<Vec<Row>> = rows.iter().map(|row| whole_lines(page, row)).collect();
    let tallest = (0..rows.len())
        .max_by_key(|&at| lines[at].len())
        .unwrap_or(0);
    let starts = |line: &Row| shows(page, &line[0]) && filled(page, line) >= 2;
    if lines
        .get(tallest)
        .is_some_and(|l| l.len() >= 3 && l.iter().all(starts))
    {
        rows.splice(tallest..=tallest, lines[tallest].clone());
        return rows;
    }
    if rows.len() == 2 && is_full_body(page, &lines[1], &rows[1]) {
        rows.splice(1..=1, lines[1].clone());
    }
    rows
}

/// Whether the body under a header is one row for each of its `lines`: two
/// or more, with every cell filled, and not code.
fn is_full_body(page: &Page<'_>, lines: &[Row], body: &Row) -> bool {
    let full = |line: &Row| filled(page, line) == line.len();
    let glyphs = body.iter().flatten().map(|&i| &page.glyphs[i]);
    let mono = glyphs.clone().filter(|glyph| glyph.mono).count();
    lines.len() >= 2 && lines.iter().all(full) && mono * 2 <= glyphs.count()
}

/// [`lines_of_row`], a line under a cell that ends in a hyphen going on the
/// one above, its first cell too.
fn whole_lines(page: &Page<'_>, row: &Row) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for line in lines_of_row(page, row) {
        match out.last_mut() {
            Some(last) if is_cut(page, last, &line) => go_on(last, line),
            _ => out.push(line),
        }
    }
    out
}

/// Whether a cell of `line` goes on a word cut in the one `above` it.
fn is_cut(page: &Page<'_>, above: &Row, line: &Row) -> bool {
    let mut cells = above.iter().zip(line);
    cells.any(|(above, below)| shows(page, below) && ends_in_a_cut(page, above))
}

/// Whether the text of `cell` ends in a letter and a hyphen.
fn ends_in_a_cut(page: &Page<'_>, cell: &[usize]) -> bool {
    let glyphs = cell.iter().rev().map(|&i| &page.glyphs[i]);
    let shown = glyphs.filter(|glyph| is_shown(glyph));
    let mut end = shown.flat_map(|glyph| glyph.text.chars().rev());
    end.next() == Some('-') && end.next().is_some_and(char::is_alphabetic)
}

/// Whether `rows`, of a table with no drawn divider, are to be told apart by
/// their lines.
pub fn ruled_only_at_header(page: &Page<'_>, rows: &[Row]) -> bool {
    rows.len() <= FEW && rows.iter().any(|row| lines_of_row(page, row).len() >= 2)
}

fn go_on(row: &mut Row, line: Row) {
    for (cell, more) in row.iter_mut().zip(line) {
        cell.extend(more);
    }
}

/// The lines of text of a row, each with the glyphs of every cell.
pub fn lines_of_row(page: &Page<'_>, row: &Row) -> Vec<Row> {
    let glyphs = row.iter().flatten().map(|&i| &page.glyphs[i]);
    let shown = glyphs.filter(|glyph| is_shown(glyph));
    let sizes = shown
        .clone()
        .map(|glyph| (glyph.size * 10.0).round() / 10.0);
    let size = most_common(sizes).unwrap_or(page.body);
    let full = shown.filter(|glyph| glyph.size >= size * SMALL);
    let mut baselines: Vec<f64> = full.map(|glyph| glyph.y).collect();
    baselines.sort_by(f64::total_cmp);
    baselines.dedup_by(|lower, upper| *lower - *upper <= size * NEW_LINE);
    split_at(page, row, &baselines)
}

/// `row` with each glyph in the line of the nearest of `baselines`.
fn split_at(page: &Page<'_>, row: &Row, baselines: &[f64]) -> Vec<Row> {
    let mut lines = vec![vec![Vec::new(); row.len()]; baselines.len()];
    for (column, cell) in row.iter().enumerate() {
        for &index in cell {
            let at = nearest(baselines, page.glyphs[index].y);
            if let Some(line) = lines.get_mut(at) {
                line[column].push(index);
            }
        }
    }
    lines
}

/// The index of the one of `baselines`, sorted, closest to `y`.
fn nearest(baselines: &[f64], y: f64) -> usize {
    let next = baselines.partition_point(|&line| line < y);
    let far = |&at: &usize| {
        baselines
            .get(at)
            .map_or(f64::INFINITY, |line| (line - y).abs())
    };
    let around = [next.saturating_sub(1), next];
    around
        .into_iter()
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or(0)
}
