//! The paths that may border a cell: all but the underlines.

use super::super::figures::marks::{Kind, Mark};
use super::super::figures::ornaments::is_underline;
use super::super::figures::runs::Run;
use super::super::figures::strokes::Stroke;
use hayro_interpret::kurbo::Rect;

/// A flat path is no taller than this; two at one height are this close, and
/// one goes on the other this close to its end, in points.
const FLAT: f64 = 2.5;
const SAME_HEIGHT: f64 = 2.5;
const NEXT: f64 = 3.5;

/// `strokes` without the underlines; one that goes on in another rule at its
/// height borders a cell and stays.
pub fn borders_of(strokes: &[Stroke], runs: &[Run]) -> Vec<Stroke> {
    let areas = strokes.iter().map(|stroke| stroke.area());
    let mut flat: Vec<Rect> = areas.filter(|area| area.height() <= FLAT).collect();
    flat.sort_by(|a, b| a.y0.total_cmp(&b.y0));
    let borders = |stroke: &&Stroke| !underlines(**stroke, runs) || goes_on(stroke.area(), &flat);
    strokes.iter().filter(borders).copied().collect()
}

fn underlines(stroke: Stroke, runs: &[Run]) -> bool {
    let mark = Mark {
        area: stroke.area(),
        kind: Kind::Stroke {
            straight: stroke.straight,
        },
    };
    is_underline(&mark, runs)
}

/// Whether a path of `flat`, sorted from the top, is at the height of `rule`
/// and starts or ends where it does.
fn goes_on(rule: Rect, flat: &[Rect]) -> bool {
    let from = flat.partition_point(|other| other.y0 < rule.y0 - SAME_HEIGHT);
    let level = flat[from..]
        .iter()
        .take_while(|o| o.y0 <= rule.y0 + SAME_HEIGHT);
    let mut others = level.filter(|other| **other != rule);
    others.any(|other| (other.x0 - rule.x1).abs() <= NEXT || (other.x1 - rule.x0).abs() <= NEXT)
}
