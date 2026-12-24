//! Where the lines that cross a page turn go: right below the ones they
//! carry on.

use super::super::super::code::first_visible;
use super::super::super::lines::Line;

/// How far the lines of a page move to carry on a block.
#[derive(Clone, Copy)]
pub struct Shift {
    pub dx: f64,
    pub dy: f64,
}

impl Shift {
    /// The move that takes `next` `dx` across and one leading of the block
    /// below `held`; `leading` is that of a block with no two lines.
    pub fn below(held: &[Line], next: &[Line], dx: f64, leading: f64) -> Self {
        let last = held.iter().rfind(|line| first_visible(line).is_some());
        let first = next.iter().find(|line| first_visible(line).is_some());
        let leading = leading_of(held, next).unwrap_or(leading);
        let ends = last.zip(first);
        let dy = ends.map_or(0.0, |(last, first)| last.y() + leading - first.y());
        Self { dx, dy }
    }

    pub fn apply(self, line: &mut Line) {
        line.shift(self.dx, self.dy);
    }

    pub fn moved(self, line: &Line) -> Line {
        let mut line = line.clone();
        self.apply(&mut line);
        line
    }
}

/// The lower quartile of the distances between the lines of the block,
/// which the gaps left by blank lines do not reach.
fn leading_of(held: &[Line], next: &[Line]) -> Option<f64> {
    let pairs = held.windows(2).chain(next.windows(2));
    let distances = pairs.map(|pair| pair[1].y() - pair[0].y());
    let mut gaps: Vec<f64> = distances.filter(|gap| *gap > 0.0).collect();
    gaps.sort_by(f64::total_cmp);
    gaps.get(gaps.len() / 4).copied()
}
