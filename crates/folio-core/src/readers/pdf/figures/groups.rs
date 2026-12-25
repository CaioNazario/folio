//! Boxes near each other, joined. A sweep down the page over the boxes
//! still in reach, so thousands of them are not compared each with all.

use hayro_interpret::kurbo::Rect;

/// The box around each group of `boxes` no more than `gap` apart, across
/// and down.
pub fn groups(boxes: &[Rect], gap: f64) -> Vec<Rect> {
    united(&mut linked(boxes, gap), boxes)
}

/// The boxes of each group of [`groups`], by their index.
pub fn members(boxes: &[Rect], gap: f64) -> Vec<Vec<usize>> {
    let mut parents = linked(boxes, gap);
    let mut found = vec![Vec::new(); boxes.len()];
    for i in 0..boxes.len() {
        found[root(&mut parents, i)].push(i);
    }
    found.retain(|group| !group.is_empty());
    found
}

/// For each box, another of its group, up to the one that stands for it.
fn linked(boxes: &[Rect], gap: f64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|&a, &b| boxes[a].y0.total_cmp(&boxes[b].y0));
    let mut parents: Vec<usize> = (0..boxes.len()).collect();
    let mut live: Vec<usize> = Vec::new();
    for i in order {
        live.retain(|&k| boxes[k].y1 + gap >= boxes[i].y0);
        join(&mut parents, boxes, &live, i, gap);
        // A box inside one in reach adds nothing to the sweep.
        if !live.iter().any(|&k| boxes[k].union(boxes[i]) == boxes[k]) {
            live.push(i);
        }
    }
    parents
}

/// Puts `i` in the group of each of the `live` boxes it is near to.
fn join(parents: &mut [usize], boxes: &[Rect], live: &[usize], i: usize, gap: f64) {
    let near = |&&k: &&usize| boxes[i].x0 <= boxes[k].x1 + gap && boxes[i].x1 >= boxes[k].x0 - gap;
    for &k in live.iter().filter(near) {
        let (own, other) = (root(parents, i), root(parents, k));
        parents[own] = other;
    }
}

fn root(parents: &mut [usize], mut i: usize) -> usize {
    while parents[i] != i {
        parents[i] = parents[parents[i]];
        i = parents[i];
    }
    i
}

fn united(parents: &mut [usize], boxes: &[Rect]) -> Vec<Rect> {
    let mut found: Vec<Option<Rect>> = vec![None; boxes.len()];
    for (i, area) in boxes.iter().enumerate() {
        let slot = &mut found[root(parents, i)];
        *slot = Some(slot.map_or(*area, |group| group.union(*area)));
    }
    found.into_iter().flatten().collect()
}
