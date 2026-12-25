//! The straight edges a page draws: its rules and the sides of its boxes.

use super::super::figures::strokes::Stroke;

/// A rule is no thicker than this, in points.
const THIN: f64 = 2.5;
/// The shortest horizontal and vertical rules, and the smallest side of a
/// box, in body sizes.
const ACROSS: f64 = 0.8;
const DOWN: f64 = 0.5;

/// A horizontal or vertical edge: its height, or its place across the page,
/// and the two ends it goes between.
#[derive(Debug, Clone, Copy)]
pub struct Edge {
    pub at: f64,
    pub from: f64,
    pub to: f64,
}

#[derive(Default)]
pub struct Edges {
    pub horizontal: Vec<Edge>,
    pub vertical: Vec<Edge>,
    /// The horizontal edges drawn as rules, not as sides of boxes.
    pub rules: Vec<Edge>,
}

pub fn edges_of(strokes: &[Stroke], body: f64) -> Edges {
    let mut edges = Edges::default();
    for stroke in strokes.iter().filter(|stroke| stroke.straight) {
        edges.add(*stroke, body);
    }
    edges
}

impl Edges {
    fn add(&mut self, stroke: Stroke, body: f64) {
        let area = stroke.area();
        let (width, height) = (area.width(), area.height());
        let edge = |at, from, to| Edge { at, from, to };
        if height <= THIN {
            if width >= body * ACROSS {
                let rule = edge(area.center().y, area.x0, area.x1);
                self.horizontal.push(rule);
                self.rules.push(rule);
            }
        } else if width <= THIN {
            if height >= body * DOWN {
                self.vertical.push(edge(area.center().x, area.y0, area.y1));
            }
        } else if width.min(height) >= body * ACROSS {
            let across = [area.y0, area.y1].map(|y| edge(y, area.x0, area.x1));
            let down = [area.x0, area.x1].map(|x| edge(x, area.y0, area.y1));
            self.horizontal.extend(across);
            self.vertical.extend(down);
        }
    }
}
