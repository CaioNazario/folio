//! What is kept of each page to tell the running heads and feet: the lines at
//! its highest and lowest heights, each height taken as one row. The glyphs of
//! one page at a time are read.

use super::super::code::is_code;
use super::super::glyphs::PageContent;
use super::super::headings::{Headings, SizeCounts};
use super::super::lines::{Line, lines_of};
use super::rules::{keys_of, shares};

/// Heights this close, in points, are one.
pub const SAME_HEIGHT: f64 = 2.0;

pub struct Row {
    pub page: usize,
    pub y: f64,
    /// The heights of the lines it is made of, from the top.
    pub line_ys: Vec<f64>,
    pub text: String,
    /// Where its leftmost and rightmost lines start, as (x, y).
    pub ends: [(f64, f64); 2],
    /// Whether all of its lines are code.
    pub code: bool,
    /// Whether another row of its page says one of its titles.
    pub again: bool,
}

impl Row {
    fn of(page: usize, mut lines: Vec<&Line>) -> Row {
        let y = lines[0].y();
        let mut line_ys: Vec<f64> = lines.iter().map(|line| line.y()).collect();
        line_ys.dedup();
        let code = lines.iter().all(|line| is_code(line));
        lines.sort_by(|a, b| a.x().total_cmp(&b.x()));
        let start = |line: &&Line| (line.x(), line.y());
        let ends = [start(&lines[0]), start(&lines[lines.len() - 1])];
        let text = lines.iter().map(|line| text_of(line)).collect::<Vec<_>>();
        Row {
            page,
            y,
            line_ys,
            text: text.join(" "),
            ends,
            code,
            again: false,
        }
    }
}

pub fn text_of(line: &Line) -> String {
    let pieces = line.pieces().into_iter();
    let text: String = pieces.map(|piece| piece.text).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The pages of a book, in short.
pub struct Survey {
    /// The highest and the lowest row of each page that has two or more, in
    /// page order.
    pub edges: Vec<Row>,
    pub headings: Headings,
}

impl Survey {
    pub fn of(pages: &[PageContent]) -> Self {
        let (mut edges, mut sizes) = (Vec::new(), SizeCounts::default());
        for (number, page) in pages.iter().enumerate() {
            let lines = lines_of(page.glyphs.clone());
            sizes.add(&lines);
            edges.extend(edges_of(rows_of(number, &lines)));
        }
        let headings = sizes.headings();
        Self { edges, headings }
    }
}

/// The written rows of a page, from the top.
fn rows_of(page: usize, lines: &[Line]) -> Vec<Row> {
    let written = lines.iter().filter(|line| !text_of(line).is_empty());
    let mut sorted: Vec<&Line> = written.collect();
    sorted.sort_by(|a, b| a.y().total_cmp(&b.y()));
    let rows = sorted.chunk_by(|a, b| b.y() - a.y() <= SAME_HEIGHT);
    rows.map(|lines| Row::of(page, lines.to_vec())).collect()
}

/// The first and the last of two or more `rows`.
fn edges_of(mut rows: Vec<Row>) -> Vec<Row> {
    if rows.len() < 2 {
        return Vec::new();
    }
    let keys: Vec<Vec<String>> = rows.iter().map(|row| keys_of(&row.text)).collect();
    let last = rows.len() - 1;
    for edge in [0, last] {
        let mut others = keys.iter().enumerate().filter(|(index, _)| *index != edge);
        rows[edge].again = others.any(|(_, other)| shares(&keys[edge], other));
    }
    rows.swap(1, last);
    rows.truncate(2);
    rows
}
