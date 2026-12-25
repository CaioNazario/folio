//! The drawings of straight paths alone that stay as text: what looks drawn
//! is the ruling or the background of it.

use hayro_interpret::kurbo::Rect;

use super::drawing::is_box;
use super::marks::Mark;
use super::region::Sheet;
use super::runs::{Run, SAME_ROW};

/// The rows of a table: this many levels, whose edges cover this share of the
/// width. A bar this long, or this large, is a stripe.
const ROWS: usize = 3;
const ACROSS: f64 = 0.9;
/// The baseline of a run in a region is this many sizes below it, at most.
const BELOW: f64 = 0.3;

impl Sheet<'_> {
    /// Whether the straight paths of `marks` are no drawing of `region`.
    pub(super) fn stays_plain(&self, region: Rect, marks: &[&Mark]) -> bool {
        let inside = self.held(region);
        if inside.is_empty() {
            return are_stripes(region, marks);
        }
        self.is_listing(region, marks, &inside, 2)
            || is_mostly_code(&inside)
            || self.is_one_row(marks)
            || self.is_grid(region, marks)
    }

    /// The runs in `region`.
    pub(super) fn held(&self, region: Rect) -> Vec<&Run> {
        let within = |run: &&Run| {
            let across = region.x0 - 1.0 <= run.x0 && run.x1 <= region.x1 + 1.0;
            let low = region.y1 + run.size * BELOW;
            across && region.y0 <= run.y && run.y <= low
        };
        self.runs.iter().filter(within).collect()
    }

    /// Boxes side by side and no more, as the header of a table.
    fn is_one_row(&self, marks: &[&Mark]) -> bool {
        let body = self.measures.body;
        let boxes = marks.iter().filter(|mark| is_box(mark, body));
        let mut rows = boxes.map(|mark| (mark.area.y0 / body).round());
        let first = rows.next();
        rows.all(|row| Some(row) == first)
    }

    /// Levels a body size apart, crossing the whole region: a table.
    fn is_grid(&self, region: Rect, marks: &[&Mark]) -> bool {
        let mut full: Vec<f64> = Vec::new();
        for level in levels(marks) {
            let y = level[0].0;
            let apart = full
                .last()
                .is_none_or(|&above| y - above >= self.measures.body);
            if apart && covered(&level, region) >= ACROSS * region.width() {
                full.push(y);
            }
        }
        full.len() >= ROWS
    }
}

fn is_mostly_code(runs: &[&Run]) -> bool {
    let mono: usize = runs.iter().map(|run| run.mono).sum();
    let letters: usize = runs.iter().map(|run| run.glyphs).sum();
    mono * 2 > letters
}

/// But for those over most of the region, bars all from side to side the
/// same way, or none: nothing to see.
fn are_stripes(region: Rect, marks: &[&Mark]) -> bool {
    let fills = |mark: &&&Mark| mark.area.area() > ACROSS * region.area();
    let bars: Vec<&&Mark> = marks.iter().filter(|mark| !fills(mark)).collect();
    let across = |mark: &&&Mark| mark.area.width() >= ACROSS * region.width();
    let down = |mark: &&&Mark| mark.area.height() >= ACROSS * region.height();
    bars.iter().all(across) || bars.iter().all(down)
}

/// An edge of a path: its height, and where it starts and ends across.
type Edge = (f64, f64, f64);

/// The top and bottom edges of `marks`, those at one height together, from
/// the top.
fn levels(marks: &[&Mark]) -> Vec<Vec<Edge>> {
    let edges = |mark: &&Mark| {
        let area = mark.area;
        [area.y0, area.y1].map(|y| (y, area.x0, area.x1))
    };
    let mut found: Vec<Edge> = marks.iter().flat_map(edges).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let level = found.chunk_by(|a, b| b.0 - a.0 <= SAME_ROW);
    level.map(<[Edge]>::to_vec).collect()
}

/// How much of the width of `region` the `edges` cover together.
fn covered(edges: &[Edge], region: Rect) -> f64 {
    let mut spans: Vec<(f64, f64)> = edges.iter().map(|edge| (edge.1, edge.2)).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut end = region.x0;
    let add = |sum: f64, (start, stop): (f64, f64)| {
        let more = (stop - start.max(end)).max(0.0);
        end = end.max(stop);
        sum + more
    };
    spans.into_iter().fold(0.0, add)
}
