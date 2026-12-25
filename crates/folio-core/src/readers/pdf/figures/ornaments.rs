//! The paths that are part of a text, not of a drawing: long rules,
//! underlines and bullets.

use super::marks::{Kind, Mark};
use super::measures::Measures;
use super::runs::Run;

/// A path thinner than this is a rule, in points.
pub(super) const THIN: f64 = 1.5;
/// A rule this share of the width of the prose divides the page.
const LONG: f64 = 0.9;
/// An underline starts this many sizes below the baseline, at most.
const UNDER: f64 = 0.4;
/// A bullet is no larger than this, in body sizes, and its text no further.
const BULLET: f64 = 0.8;
const BULLET_GAP: f64 = 1.5;
/// Paths this close touch, in points.
const TOUCHING: f64 = 1.5;

/// `marks` without those that do not count for a figure.
pub fn counted(marks: Vec<Mark>, runs: &[Run], measures: &Measures) -> Vec<Mark> {
    let near = Neighbors::of(&marks);
    let counts = |mark: &&Mark| {
        !is_long_rule(mark, measures)
            && !is_underline(mark, runs)
            && !(is_bullet(mark, runs, measures) && !near.touched(mark))
    };
    marks.iter().filter(counts).copied().collect()
}

fn is_long_rule(mark: &Mark, measures: &Measures) -> bool {
    let thin = mark.area.width().min(mark.area.height()) < THIN;
    thin && mark.area.width() > measures.prose_width * LONG
}

pub fn is_underline(mark: &Mark, runs: &[Run]) -> bool {
    let area = mark.area;
    let under = |run: &Run| {
        let below = area.y0 - run.y;
        let within = run.x0 - 2.0 <= area.x0 && area.x1 <= run.x1 + 2.0;
        (-1.0..=run.size * UNDER).contains(&below) && within
    };
    matches!(mark.kind, Kind::Stroke { .. }) && area.height() < THIN && runs.iter().any(under)
}

/// A dot or a square right before the text of a line.
pub fn is_bullet(mark: &Mark, runs: &[Run], measures: &Measures) -> bool {
    let (area, body) = (mark.area, measures.body);
    let small = area.width().max(area.height()) <= body * BULLET;
    let level = |run: &Run| {
        let middle = run.y - run.size * 0.3;
        let gap = run.x0 - area.x1;
        let beside = (0.0..=body * BULLET_GAP).contains(&gap);
        beside && (area.y0 - body * 0.5..=area.y1 + body * 0.5).contains(&middle)
    };
    matches!(mark.kind, Kind::Stroke { .. }) && small && runs.iter().any(level)
}

/// The marks from the top down, to look only at those in reach of one.
struct Neighbors {
    sorted: Vec<Mark>,
    /// The lowest bottom up to each of them.
    reach: Vec<f64>,
}

impl Neighbors {
    fn of(marks: &[Mark]) -> Self {
        let mut sorted = marks.to_vec();
        sorted.sort_by(|a, b| a.area.y0.total_cmp(&b.area.y0));
        let lowest = |low: &mut f64, mark: &Mark| {
            *low = low.max(mark.area.y1);
            Some(*low)
        };
        let reach = sorted.iter().scan(0.0, lowest).collect();
        Self { sorted, reach }
    }

    /// Whether another mark touches `mark`.
    fn touched(&self, mark: &Mark) -> bool {
        let area = mark.area.inflate(TOUCHING, TOUCHING);
        let end = self
            .sorted
            .partition_point(|other| other.area.y0 <= area.y1);
        let reached = (0..end).rev().take_while(|&i| self.reach[i] >= area.y0);
        let meets = |i: &usize| {
            let other = self.sorted[*i].area;
            other.x0 <= area.x1 && other.x1 >= area.x0 && other.y1 >= area.y0
        };
        // The mark itself is one of those met.
        reached.filter(meets).nth(1).is_some()
    }
}
