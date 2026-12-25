//! Whether what is ruled is a table, and one that can be rebuilt.

use std::iter;

use hayro_interpret::kurbo::{Point, Rect};

use super::Page;
use super::rows::{Row, shows};
use super::split::lines_of_row;
use crate::readers::pdf::figures::marks::{Kind, Mark};
use crate::readers::pdf::figures::ornaments::is_bullet;
use crate::readers::pdf::figures::runs::is_shown;

/// An inner rule is this far inside the table and apart from its levels, and
/// ends this close to a divider or to an end of the table, in points.
const INNER: f64 = 3.0;
const AT_DIVIDER: f64 = 4.0;
/// The shortest inner rule that splits cells, in body sizes.
const SHORT: f64 = 1.5;
/// A glyph this far past both sides of a divider is over it, in points.
const PAST: f64 = 1.0;
/// Shares of monospaced glyphs, and the lines of a tall row of a listing.
const MOSTLY_CODE: f64 = 0.8;
const HALF: f64 = 0.5;
const TALL: usize = 3;
/// The share of a table that a picture covers when it is over one, and the
/// points looked at on each side.
const COVERED: f64 = 0.9;
const POINTS: u32 = 20;

/// A table whose region, levels and dividers are known.
pub struct Outline<'a> {
    pub region: Rect,
    pub levels: &'a [f64],
    pub seps: &'a [f64],
}

/// Whether a rule between two levels of `table` goes from divider to
/// divider, as under a cell merged with the one above.
pub fn has_inner_rule(page: &Page<'_>, table: &Outline<'_>) -> bool {
    let region = table.region;
    let apart = |y: f64| table.levels.iter().all(|level| (y - level).abs() > INNER);
    let ends = [region.x0, region.x1];
    let at_divider = |x: f64| {
        let mut dividers = ends.iter().chain(table.seps);
        dividers.any(|divider| (x - divider).abs() <= AT_DIVIDER)
    };
    page.edges.rules.iter().any(|rule| {
        let inside = region.y0 + INNER < rule.at && rule.at < region.y1 - INNER;
        let long = rule.to - rule.from >= page.body * SHORT;
        inside && apart(rule.at) && long && at_divider(rule.from) && at_divider(rule.to)
    })
}

/// Whether a cell holds code of two lines or more that start apart, whose
/// indentation would be lost.
pub fn has_indented_code(page: &Page<'_>, rows: &[Row]) -> bool {
    rows.iter()
        .flatten()
        .any(|cell| is_indented_code(page, cell))
}

fn is_indented_code(page: &Page<'_>, cell: &[usize]) -> bool {
    if mono_share(page, cell) <= MOSTLY_CODE {
        return false;
    }
    let lines = lines_of_row(page, &vec![cell.to_vec()]);
    let filled = lines.iter().filter(|line| shows(page, &line[0]));
    let starts: Vec<f64> = filled.map(|line| start_of(page, &line[0])).collect();
    starts.iter().any(|x| (x - starts[0]).abs() >= 1.0)
}

/// Where the text of one line of a cell starts, across the page.
fn start_of(page: &Page<'_>, line: &[usize]) -> f64 {
    let shown = line
        .iter()
        .map(|&i| &page.glyphs[i])
        .filter(|g| is_shown(g));
    shown.map(|glyph| glyph.x).fold(f64::INFINITY, f64::min)
}

/// Whether a glyph of `rows` runs a point past both sides of a divider.
pub fn crosses_divider(page: &Page<'_>, rows: &[Row], seps: &[f64]) -> bool {
    let mut glyphs = rows.iter().flatten().flatten().map(|&i| &page.glyphs[i]);
    glyphs.any(|glyph| {
        let crossed = |sep: &f64| glyph.x < sep - PAST && glyph.end > sep + PAST;
        is_shown(glyph) && seps.iter().any(crossed)
    })
}

/// Whether `rows`, with no drawn divider, are a listing with a background or
/// a frame for each of its lines.
pub fn is_listing(page: &Page<'_>, rows: &[Row]) -> bool {
    let all: Vec<usize> = rows.iter().flatten().flatten().copied().collect();
    let first: Vec<usize> = rows[0].iter().flatten().copied().collect();
    let tall = || rows.iter().any(|row| lines_of_row(page, row).len() >= TALL);
    let code = mono_share(page, &all);
    let mostly = code > MOSTLY_CODE && mono_share(page, &first) > MOSTLY_CODE;
    let boxed = code > HALF && (rows.len() == 2 || tall()) && mono_share(page, &first) >= HALF;
    mostly || boxed
}

/// The share of the glyphs shown of `cell` that are monospaced.
fn mono_share(page: &Page<'_>, cell: &[usize]) -> f64 {
    let shown = cell
        .iter()
        .map(|&i| &page.glyphs[i])
        .filter(|g| is_shown(g));
    let mono = shown.clone().filter(|glyph| glyph.mono).count();
    mono as f64 / shown.count().max(1) as f64
}

/// Whether a slanted or curved path, and no bullet, is drawn in `region`: a
/// figure is there.
pub fn has_drawing(page: &Page<'_>, region: Rect) -> bool {
    let inside = page
        .strokes
        .iter()
        .filter(|stroke| !stroke.straight && region.contains(stroke.area().center()));
    let mut marks = inside.map(|stroke| Mark {
        area: stroke.area(),
        kind: Kind::Stroke { straight: false },
    });
    let Some(first) = marks.next() else {
        return false;
    };
    iter::once(first)
        .chain(marks)
        .any(|mark| !is_bullet(&mark, &page.runs, page.measures))
}

/// Whether a raster image is drawn in `region`.
pub fn holds_image(page: &Page<'_>, region: Rect) -> bool {
    let mut areas = page.images.iter().map(|image| image.area);
    areas.any(|area| region.contains(area.center()))
}

/// Whether a cell of `rows` shows a glyph no reader can be sure of: one of
/// the private use area, the replacement character or a control.
pub fn has_unreadable(page: &Page<'_>, rows: &[Row]) -> bool {
    let unsure =
        |c: char| ('\u{e000}'..='\u{f8ff}').contains(&c) || c == '\u{fffd}' || c.is_control();
    let mut glyphs = rows.iter().flatten().flatten().map(|&i| &page.glyphs[i]);
    glyphs.any(|glyph| is_shown(glyph) && glyph.text.chars().any(unsure))
}

/// Whether raster images, together, cover nine tenths of `region`, told by a
/// grid of points over it: what is ruled there is on a picture.
pub fn is_over_picture(page: &Page<'_>, region: Rect) -> bool {
    let at = |from: f64, size: f64, i: u32| from + size * (f64::from(i) + 0.5) / f64::from(POINTS);
    let points = (0..POINTS * POINTS).map(|i| {
        let x = at(region.x0, region.width(), i % POINTS);
        Point::new(x, at(region.y0, region.height(), i / POINTS))
    });
    let covered = |point: &Point| page.images.iter().any(|i| i.area.contains(*point));
    points.filter(covered).count() as f64 >= f64::from(POINTS * POINTS) * COVERED
}
