//! The drawings no caption names.

use std::collections::{HashMap, HashSet};

use hayro_interpret::kurbo::Rect;

use super::groups::members;
use super::marks::{Kind, Mark};
use super::measures::Measures;
use super::region::{Figure, Place, Sheet, box_of, gap, joined};
use super::reject::MIN_SIDE;
use super::runs::{Run, runs_of};
use crate::captions::is_caption;
use crate::readers::pdf::glyphs::PageContent;

/// Paths this close, in body sizes, are one drawing.
const APART: f64 = 0.9;
/// A label is narrower than this share of the width of the prose.
const LABEL_SHARE: f64 = 0.45;
/// And starts farther than this from the margin, in points.
const MARGIN_SLACK: f64 = 2.0;
/// The shorter side of a box, in body sizes, at least.
const BOX_SIDE: f64 = 0.6;
/// A letter takes this share of the square of the body size, and a region
/// with more of it covered than this is text.
const LETTER: f64 = 0.5;
const MOSTLY: f64 = 0.5;
/// An ornament is on this many pages at least, and its longer side no more
/// than this many body sizes.
const ORNAMENT_PAGES: usize = 3;
const ORNAMENT_SIDE: f64 = 5.0;

/// The drawings of `page` kept as images without a caption, but those that
/// meet a `captioned` figure or one of the `tables`.
pub fn drawings_of(
    page: &PageContent,
    measures: &Measures,
    captioned: &[Figure],
    tables: &[Rect],
) -> Vec<Figure> {
    if page.strokes.is_empty() {
        return Vec::new();
    }
    let sheet = unframed(page, measures, tables);
    let labels = sheet.labels();
    let marks = sheet.marks.iter().map(|mark| mark.area);
    let boxes: Vec<Rect> = marks.chain(labels).collect();
    let groups = members(&boxes, measures.body * APART);
    let apart = |found: &Figure| {
        let meets = |old: &Figure| gap(old.region, found.region) <= 0.0;
        let tabled = |table: &Rect| table.intersect(found.region).area() > 0.0;
        !captioned.iter().any(meets) && !tables.iter().any(tabled)
    };
    let drawings = groups
        .iter()
        .filter_map(|group| sheet.drawing(group, &boxes));
    // Two groups may grow into one listing: what meets is one drawing.
    drawings.filter(apart).fold(Vec::new(), joined)
}

/// Takes out of the figures of each page the small drawings without a
/// caption that are of one size on several pages: they are ornaments.
pub fn leave_out_ornaments(pages: &mut [Vec<Figure>], measures: &Measures) {
    let small = |figure: &Figure| {
        let side = figure.region.width().max(figure.region.height());
        matches!(figure.place, Place::Height) && side <= measures.body * ORNAMENT_SIDE
    };
    let mut seen: HashMap<(i64, i64), usize> = HashMap::new();
    for figures in pages.iter() {
        let sizes: HashSet<_> = figures.iter().filter(|f| small(f)).map(size_of).collect();
        for size in sizes {
            *seen.entry(size).or_default() += 1;
        }
    }
    let repeated = |f: &Figure| small(f) && seen[&size_of(f)] >= ORNAMENT_PAGES;
    for figures in pages {
        figures.retain(|figure| !repeated(figure));
    }
}

/// The width and height of `figure`, to the point.
fn size_of(figure: &Figure) -> (i64, i64) {
    let region = figure.region;
    (
        region.width().round() as i64,
        region.height().round() as i64,
    )
}

/// `page` without its frames and without what is drawn in `tables`.
fn unframed<'a>(page: &PageContent, measures: &'a Measures, tables: &[Rect]) -> Sheet<'a> {
    let mut sheet = Sheet::of(page, runs_of(&page.glyphs), measures);
    sheet.take_out_frames();
    let outside = |mark: &Mark| {
        !tables
            .iter()
            .any(|table| table.contains(mark.area.center()))
    };
    sheet.marks.retain(outside);
    sheet
}

impl Sheet<'_> {
    fn take_out_frames(&mut self) {
        let marks = std::mem::take(&mut self.marks);
        let drawn = marks.into_iter().filter(|mark| !self.is_frame(mark));
        self.marks = drawn.collect();
    }

    /// The boxes of the short runs next to a mark, off the margin.
    fn labels(&self) -> Vec<Rect> {
        let short = |run: &&Run| {
            let narrow = run.width() < self.measures.prose_width * LABEL_SHARE;
            let off = (run.x0 - self.margin).abs() > MARGIN_SLACK;
            narrow && off && !is_caption(&run.text) && !self.is_title(run)
        };
        let reach = self.measures.body * APART;
        let near = |area: &Rect| self.marks.iter().any(|mark| gap(mark.area, *area) <= reach);
        let boxes = self.runs.iter().filter(short).map(box_of);
        boxes.filter(near).collect()
    }

    /// Whether `region` is too small for a drawing, or is mostly text.
    fn is_unfit(&self, region: Rect) -> bool {
        let body = self.measures.body;
        let (long, short) = (
            region.width().max(region.height()),
            region.width().min(region.height()),
        );
        let inside = self.held(region);
        let letters: usize = inside.iter().map(|run| run.glyphs).sum();
        let written = letters as f64 * body * body * LETTER;
        long < MIN_SIDE || short < body || written > region.area() * MOSTLY
    }

    /// The drawing of `group`, indexes of the marks and then of the labels,
    /// when it is to be an image.
    fn drawing(&self, group: &[usize], boxes: &[Rect]) -> Option<Figure> {
        let marks: Vec<&Mark> = group.iter().filter_map(|&i| self.marks.get(i)).collect();
        if marks.is_empty() {
            return None;
        }
        if !is_drawn(&marks, group.len() > marks.len(), self.measures.body) {
            return None;
        }
        let areas = group.iter().map(|&i| boxes[i]);
        let drawn = areas.reduce(|a, b| a.union(b))?;
        let region = self.extent(drawn, marks.iter().any(|mark| is_slanted(mark)))?;
        let plain = marks.iter().all(|mark| is_straight(mark));
        let stays = self.is_unfit(region) || plain && self.stays_plain(region, &marks);
        (!stays).then_some(Figure {
            region,
            place: Place::Height,
        })
    }
}

/// Whether `marks` make a drawing: two slanted strokes, three boxes, or a
/// slanted stroke with a box or a label.
fn is_drawn(marks: &[&Mark], labelled: bool, body: f64) -> bool {
    let slanted = marks.iter().filter(|mark| is_slanted(mark)).count();
    let boxes = marks.iter().filter(|mark| is_box(mark, body)).count();
    slanted >= 2 || boxes >= 3 || slanted == 1 && (boxes >= 1 || labelled)
}

fn is_slanted(mark: &Mark) -> bool {
    mark.kind == Kind::Stroke { straight: false }
}

fn is_straight(mark: &Mark) -> bool {
    mark.kind == Kind::Stroke { straight: true }
}

/// A straight path that is more than a rule: a box.
pub(super) fn is_box(mark: &Mark, body: f64) -> bool {
    let side = mark.area.width().min(mark.area.height());
    is_straight(mark) && side >= body * BOX_SIDE
}
