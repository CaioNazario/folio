//! Where the columns of a band of a table split.

use super::edges::Edge;
use super::levels::merged;

/// A divider is this far inside the ends of the table, and the edges this
/// close across are one, in points.
const INSIDE: f64 = 4.0;
/// A divider may miss the larger of this share of the height and this many
/// points.
const MISSING: f64 = 0.07;
const MISSING_POINTS: f64 = 5.0;

pub struct Columns {
    pub seps: Vec<f64>,
    /// Whether the dividers are drawn, and not the blank strips no glyph
    /// touches.
    pub ruled: bool,
    /// Whether a divider covers only part of the height, as next to merged
    /// cells.
    pub partial: bool,
}

/// The dividers drawn across a band: where those from top to bottom are, and
/// how much of the height each of the others covers.
pub struct Drawn {
    full: Vec<f64>,
    partial: Vec<f64>,
}

/// The narrowest blank strip between two columns, in body sizes.
const STRIP: f64 = 0.6;

/// The dividers drawn, or without any the middle of each blank strip
/// between the `spans` of the glyphs.
pub fn columns(drawn: Drawn, spans: &[(f64, f64)], body: f64) -> Columns {
    let ruled = !drawn.full.is_empty();
    let partial = ruled && drawn.partial.iter().any(|&covered| covered >= body);
    let strips = spans.windows(2).map(|pair| (pair[0].1 + pair[1].0) / 2.0);
    let seps = if ruled { drawn.full } else { strips.collect() };
    Columns {
        seps,
        ruled,
        partial,
    }
}

/// `spans` with those of the `added` glyphs, apart only by a blank strip.
pub fn widened(
    mut spans: Vec<(f64, f64)>,
    added: impl Iterator<Item = (f64, f64)>,
    body: f64,
) -> Vec<(f64, f64)> {
    spans.extend(added);
    merged(spans, body * STRIP)
}

/// The dividers drawn in the band from `y0` to `y1`.
pub fn drawn(vertical: &[Edge], (x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> Drawn {
    let inside = |edge: &&Edge| {
        x0 + INSIDE < edge.at && edge.at < x1 - INSIDE && edge.to > y0 && edge.from < y1
    };
    let mut edges: Vec<&Edge> = vertical.iter().filter(inside).collect();
    edges.sort_by(|a, b| a.at.total_cmp(&b.at));
    let height = y1 - y0;
    let needed = height - (height * MISSING).max(MISSING_POINTS);
    let (mut full, mut partial) = (Vec::new(), Vec::new());
    let mut rest = edges.as_slice();
    while let Some(first) = rest.first() {
        let count = rest.partition_point(|edge| edge.at - first.at <= INSIDE);
        match covered(&rest[..count], (y0, y1)) {
            covered if covered >= needed => full.push(first.at),
            covered => partial.push(covered),
        }
        rest = &rest[count..];
    }
    Drawn { full, partial }
}

/// How much of the height from `y0` to `y1` the `edges` of one divider cover.
fn covered(edges: &[&Edge], (y0, y1): (f64, f64)) -> f64 {
    let clipped = edges.iter().map(|e| (e.from.max(y0), e.to.min(y1)));
    let spans = merged(clipped.collect(), INSIDE);
    spans.iter().map(|span| span.1 - span.0).sum()
}
