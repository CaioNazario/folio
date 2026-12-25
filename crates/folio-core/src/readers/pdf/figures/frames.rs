//! The straight paths that only surround text: the background or the frame of
//! code or of a note. They are no part of a drawing.

use hayro_interpret::kurbo::Rect;

use super::marks::{Kind, Mark};
use super::ornaments::THIN;
use super::region::Sheet;
use super::runs::Run;

/// A background of code in a sentence is no taller than this, in body sizes,
/// and the line through it is this many times wider.
const WORD_HEIGHT: f64 = 2.0;
const LINE_PAST: f64 = 1.3;
/// A path this share of the width of the prose frames the text in it.
const WIDE: f64 = 0.6;
/// A band is at least this share of the width of the prose, and lower than
/// this many body sizes.
const BAND_WIDTH: f64 = 0.9;
const BAND_HEIGHT: f64 = 3.0;
/// Text this close to the edge of a path is in it, in points.
const SLACK: f64 = 3.0;

impl Sheet<'_> {
    pub(super) fn is_frame(&self, mark: &Mark) -> bool {
        let (width, height) = (mark.area.width(), mark.area.height());
        let straight = mark.kind == Kind::Stroke { straight: true };
        if !straight || width.min(height) < THIN {
            return false;
        }
        let measures = self.measures;
        let band = width >= measures.prose_width * BAND_WIDTH;
        band && height < measures.body * BAND_HEIGHT
            || self.is_around(mark.area)
            || self.is_behind_words(mark.area)
    }

    fn is_behind_words(&self, area: Rect) -> bool {
        let low = area.height() <= self.measures.body * WORD_HEIGHT;
        let through = |run: &Run| passes(area, run) && run.width() > area.width() * LINE_PAST;
        low && self.runs.iter().any(through)
    }

    fn is_around(&self, area: Rect) -> bool {
        let wide = area.width() >= self.measures.prose_width * WIDE;
        wide && self.runs.iter().any(|run| holds(area, run))
    }
}

/// Whether `run` is inside `area`.
fn holds(area: Rect, run: &Run) -> bool {
    let area = area.inflate(SLACK, SLACK);
    let middle = run.y - run.size * 0.3;
    let across = area.x0 <= run.x0 && run.x1 <= area.x1;
    across && area.y0 <= middle && middle <= area.y1
}

/// Whether the line of `run` goes through `area`.
fn passes(area: Rect, run: &Run) -> bool {
    let middle = run.y - run.size * 0.3;
    let level = area.y0 <= middle && middle <= area.y1;
    level && run.x0 < area.x1 && run.x1 > area.x0
}
