//! The heights a table may be ruled at: horizontal edges with the same two
//! ends.

use std::collections::BTreeMap;

use super::edges::Edge;

/// Edges this close in height are one level, in points.
const SAME_LEVEL: f64 = 2.5;
/// Ends this close are joined, in points.
const JOINED: f64 = 3.5;
/// Two levels have the same ends within this, in points.
const SAME_END: f64 = 4.0;
/// The narrowest table and the closest two of its levels, in body sizes.
const NARROWEST: f64 = 6.0;
const APART: f64 = 0.7;

/// The levels that share two ends, from the top down.
pub struct Candidate {
    pub x0: f64,
    pub x1: f64,
    pub levels: Vec<f64>,
}

/// `spans` in order, those no further apart than `gap` made one.
pub fn merged(mut spans: Vec<(f64, f64)>, gap: f64) -> Vec<(f64, f64)> {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (from, to) in spans {
        match out.last_mut() {
            Some(last) if from - last.1 <= gap => last.1 = last.1.max(to),
            _ => out.push((from, to)),
        }
    }
    out
}

/// The edges at one height, joined end to end.
fn levels(edges: &[Edge]) -> Vec<(f64, Vec<(f64, f64)>)> {
    let mut sorted: Vec<&Edge> = edges.iter().collect();
    sorted.sort_by(|a, b| a.at.total_cmp(&b.at));
    let level = |group: &[&Edge]| {
        let spans = group.iter().map(|edge| (edge.from, edge.to)).collect();
        (group[0].at, merged(spans, JOINED))
    };
    let mut out = Vec::new();
    let mut rest = sorted.as_slice();
    while let Some(first) = rest.first() {
        let count = rest.partition_point(|edge| edge.at - first.at <= SAME_LEVEL);
        out.push(level(&rest[..count]));
        rest = &rest[count..];
    }
    out
}

/// The groups of two levels or more with the same ends.
pub fn candidates(edges: &[Edge], body: f64) -> Vec<Candidate> {
    let mut found = Vec::new();
    // The groups by their left end, so each span looks only at those near.
    let mut lefts: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (y, spans) in levels(edges) {
        for span in spans.into_iter().filter(|s| s.1 - s.0 >= body * NARROWEST) {
            add(&mut found, &mut lefts, span, y);
        }
    }
    found.retain_mut(|candidate: &mut Candidate| {
        candidate
            .levels
            .dedup_by(|lower, upper| *lower - *upper < body * APART);
        candidate.levels.len() >= 2
    });
    found
}

/// Adds the level at `y` to the group with the ends of `span`.
fn add(
    found: &mut Vec<Candidate>,
    lefts: &mut BTreeMap<i64, Vec<usize>>,
    (x0, x1): (f64, f64),
    y: f64,
) {
    let near = (x0 - SAME_END).floor() as i64..=(x0 + SAME_END).ceil() as i64;
    let mut close = lefts.range(near).flat_map(|(_, groups)| groups);
    let same = |&&group: &&usize| {
        let old: &Candidate = &found[group];
        (old.x0 - x0).abs() <= SAME_END && (old.x1 - x1).abs() <= SAME_END
    };
    if let Some(&group) = close.find(same) {
        return found[group].levels.push(y);
    }
    lefts
        .entry(x0.floor() as i64)
        .or_default()
        .push(found.len());
    found.push(Candidate {
        x0,
        x1,
        levels: vec![y],
    });
}
