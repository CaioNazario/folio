//! What a page draws with paths.

use hayro_interpret::kurbo::{BezPath, ParamCurve, PathSeg, Point, Rect, Shape};
use hayro_interpret::{DrawProps, Paint};

/// A level segment moves no more than this on the other axis, in points.
const LEVEL: f64 = 0.5;
/// An outline this close to the edge of its box hugs it, in points: a
/// rectangle with round corners does.
const HUG: f64 = 6.0;
/// A path that covers more than this share of its box is a box.
const FULL: f64 = 0.9;
/// A colour with every channel this high is as white as the page.
const WHITE: u8 = 250;
/// What covers more than this share of the page is its background.
const MOST_OF_PAGE: f64 = 0.8;

/// The box of one path on the page, kept small: a page may have thousands.
#[derive(Debug, Clone, Copy)]
pub struct Stroke {
    area: [f32; 4],
    /// Whether it is level or upright all along, or hugs its box.
    pub straight: bool,
}

impl Stroke {
    pub fn area(self) -> Rect {
        let [x0, y0, x1, y1] = self.area.map(f64::from);
        Rect::new(x0, y0, x1, y1)
    }
}

/// The paths of one page as it is drawn.
pub struct Strokes {
    page: Rect,
    /// The box each open clip leaves seen.
    clips: Vec<Rect>,
    found: Vec<Stroke>,
}

impl Strokes {
    pub fn new(page: Rect) -> Self {
        Self {
            page,
            clips: Vec::new(),
            found: Vec::new(),
        }
    }

    pub fn clip(&mut self, to: Rect) {
        let seen = self.seen().intersect(to);
        self.clips.push(seen);
    }

    pub fn unclip(&mut self) {
        self.clips.pop();
    }

    fn seen(&self) -> Rect {
        self.clips.last().copied().unwrap_or(self.page)
    }

    pub fn add(&mut self, path: &BezPath, props: &DrawProps<'_>) {
        if !shows(&props.paint) {
            return;
        }
        let path = props.transform * path.clone();
        let bounds = path.bounding_box();
        let Some(area) = shown_part(bounds, self.seen(), self.page) else {
            return;
        };
        let straight = is_straight(&path, bounds);
        let area = [area.x0, area.y0, area.x1, area.y1].map(|side| side as f32);
        self.found.push(Stroke { area, straight });
    }

    pub fn found(self) -> Vec<Stroke> {
        self.found
    }
}

/// The part of `area` seen through `clip`, when it is on the page and is not
/// most of it.
pub fn shown_part(area: Rect, clip: Rect, page: Rect) -> Option<Rect> {
    let apart = area.x0 > clip.x1 || area.x1 < clip.x0 || area.y0 > clip.y1 || area.y1 < clip.y0;
    let part = area.intersect(clip);
    let most = part.area() > page.area() * MOST_OF_PAGE;
    (!apart && !most).then_some(part)
}

/// Whether `paint` leaves a mark on a white page.
fn shows(paint: &Paint<'_>) -> bool {
    let Paint::Color(color) = paint else {
        return true;
    };
    let [red, green, blue, alpha] = color.to_rgba().to_rgba8();
    alpha > 0 && red.min(green).min(blue) < WHITE
}

/// Whether `path`, whose box is `area`, is made of level and upright
/// segments, or is an outline that stays on the edge of the box.
fn is_straight(path: &BezPath, area: Rect) -> bool {
    let level = |segment: PathSeg| match segment {
        PathSeg::Line(line) => {
            (line.p0.x - line.p1.x).abs() < LEVEL || (line.p0.y - line.p1.y).abs() < LEVEL
        }
        _ => false,
    };
    path.segments().all(level) || path.segments().count() >= 3 && is_boxed(path, area)
}

fn is_boxed(path: &BezPath, area: Rect) -> bool {
    let edge = |p: Point| {
        let across = (p.x - area.x0).min(area.x1 - p.x);
        across.min(p.y - area.y0).min(area.y1 - p.y) <= HUG
    };
    let full = area.area() > 0.0 && path.area().abs() / area.area() > FULL;
    let hugs = |s: PathSeg| [0.0, 0.5, 1.0].iter().all(|&t| edge(s.eval(t)));
    full || path.segments().all(hugs)
}
