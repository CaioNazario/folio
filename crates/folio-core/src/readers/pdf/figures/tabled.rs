//! How the tables of a page and its figures share it.

use hayro_interpret::kurbo::Rect;

use super::region::{Figure, Place, joined};
use crate::readers::pdf::tables::Found;

/// Leaves out the tables a figure covers, and has those it only meets drawn
/// with it.
pub fn settle(tables: &mut Vec<Found>, figures: &[Figure]) {
    let covers = |figure: &Figure, table: &Found| {
        shared(figure.region, table.region) * 2.0 >= table.region.area()
    };
    tables.retain(|table| !figures.iter().any(|figure| covers(figure, table)));
    for table in tables {
        let met = |figure: &Figure| shared(figure.region, table.region) > 0.0;
        if figures.iter().any(met) {
            table.rows = None;
        }
    }
}

fn shared(a: Rect, b: Rect) -> f64 {
    let common = a.intersect(b);
    common.width().max(0.0) * common.height().max(0.0)
}

/// `figures` with an image of each of `tables` that cannot be rebuilt, which
/// leaves them.
pub fn with_drawn(figures: Vec<Figure>, tables: &mut Vec<Found>) -> Vec<Figure> {
    let (built, drawn): (Vec<Found>, Vec<Found>) =
        tables.drain(..).partition(|table| table.rows.is_some());
    *tables = built;
    let images = drawn.into_iter().map(|table| Figure {
        region: table.region,
        place: Place::Height,
    });
    images.fold(figures, joined)
}
