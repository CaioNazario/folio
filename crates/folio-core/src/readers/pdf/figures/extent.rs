//! How far the region of a drawing without a caption goes.

use hayro_interpret::kurbo::Rect;

use super::region::{Sheet, box_of, cuts};
use super::runs::Run;

/// A line of code has at least this many monospaced letters.
const CODE_LETTERS: usize = 3;
/// The next line of a listing is at most this many sizes away, in a size
/// that differs less than this, in points, and no farther across than this.
const NEXT_LINE: f64 = 2.6;
const SAME_SIZE: f64 = 0.5;
const ASIDE: f64 = 40.0;

impl Sheet<'_> {
    /// The region of what is `drawn`: grown over the runs its edge cuts
    /// and, when something `slanted` points into a listing, over all of it.
    /// `None` when it would cut a line of prose, or holds one.
    pub(super) fn extent(&self, drawn: Rect, slanted: bool) -> Option<Rect> {
        let mut region = self.uncut(drawn)?;
        if slanted {
            region = self.uncut(self.over_listing(region))?;
        }
        (!self.holds_text(region)).then_some(region)
    }

    fn holds_text(&self, region: Rect) -> bool {
        let prose = self.prose().any(|y| region.y0 < y && y < region.y1);
        let text = |run: &Run| is_in(region, run) && self.is_text(run);
        prose || self.runs.iter().any(text)
    }

    /// `region` grown until its edge cuts no run.
    fn uncut(&self, mut region: Rect) -> Option<Rect> {
        loop {
            let before = region;
            for run in &self.runs {
                region = self.with_cut(region, run)?;
            }
            if region == before {
                return Some(region);
            }
        }
    }

    fn with_cut(&self, region: Rect, run: &Run) -> Option<Rect> {
        if !cuts(region, run) {
            return Some(region);
        }
        (!self.is_text(run)).then(|| region.union(box_of(run)))
    }

    /// `region` with the lines of code that go on from one inside it.
    fn over_listing(&self, mut region: Rect) -> Rect {
        let code = |run: &&Run| run.is_code() && run.mono >= CODE_LETTERS;
        let code: Vec<&Run> = self.runs.iter().filter(code).collect();
        loop {
            let before = region;
            for line in &code {
                if goes_on_from(region, line, &code) {
                    region = region.union(box_of(line));
                }
            }
            if region == before {
                return region;
            }
        }
    }
}

/// Whether `line` is next to one of the lines of `code` in `region`.
fn goes_on_from(region: Rect, line: &Run, code: &[&Run]) -> bool {
    let aside = line.x1 < region.x0 - ASIDE || line.x0 > region.x1 + ASIDE;
    let next = |other: &&Run| {
        let near = (other.y - line.y).abs() <= line.size * NEXT_LINE;
        near && (other.size - line.size).abs() < SAME_SIZE && is_in(region, other)
    };
    !aside && code.iter().any(next)
}

fn is_in(region: Rect, run: &Run) -> bool {
    let across = region.x0 - 1.0 <= run.x0 && run.x1 <= region.x1 + 1.0;
    across && region.y0 <= run.y && run.y <= region.y1
}
