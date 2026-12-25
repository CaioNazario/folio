//! The regions that stay as they are: what looks drawn is only the
//! decoration of text, or is an image already.

use std::collections::BTreeMap;

use hayro_interpret::kurbo::Rect;

use super::groups::groups;
use super::marks::{Kind, Mark};
use super::region::Sheet;
use super::runs::Run;

/// A region smaller than this on its longer side is an icon.
pub(super) const MIN_SIDE: f64 = 24.0;
/// A straight path this share of the region goes from side to side of it.
const SPANS: f64 = 0.8;
/// A run with this many monospaced letters is a line of code.
const CODE_LETTERS: usize = 15;
/// A rule is no taller than this, in points, and at least this many body
/// sizes long.
const RULE_HEIGHT: f64 = 3.0;
const RULE_LENGTH: f64 = 3.0;
/// Paths this close are one group, in points.
const TOUCHING: f64 = 1.0;
/// Paths this close, in body sizes, are one drawing.
const APART: f64 = 0.9;

impl Sheet<'_> {
    /// Whether `region`, drawn by `band`, is better left as it is.
    pub fn stays(&self, region: Rect, band: &[&Mark], caption: &Run) -> bool {
        let small = region.width().max(region.height()) < MIN_SIDE;
        small
            || self.only_rules(band)
            || self.is_listing(region, band, &self.inside(region, caption), 2)
            || self.is_picture(region, band, caption)
    }

    /// One raster image with no label, at most framed: it is a figure
    /// already.
    fn is_picture(&self, region: Rect, band: &[&Mark], caption: &Run) -> bool {
        let mut images = band.iter().filter(|mark| mark.kind == Kind::Image);
        let (Some(image), None) = (images.next(), images.next()) else {
            return false;
        };
        let around = image.area.inflate(-TOUCHING, -TOUCHING);
        let frames = |mark: &&Mark| {
            let straight = mark.kind == Kind::Stroke { straight: true };
            mark.kind == Kind::Image || straight && mark.area.union(around) == mark.area
        };
        band.iter().all(frames) && self.inside(region, caption).is_empty()
    }

    /// Nothing but level rules, as above and below a text. They are taken in
    /// groups: a curve may be made of tiny flat strokes.
    fn only_rules(&self, band: &[&Mark]) -> bool {
        let drawn = |mark: &&Mark| mark.kind == Kind::Image || mark.area.height() > RULE_HEIGHT;
        if band.iter().any(drawn) {
            return false;
        }
        let areas: Vec<Rect> = band.iter().map(|mark| mark.area).collect();
        // All of it level: what is left of a long rule, as its ends.
        let all = areas.iter().copied().reduce(|a, b| a.union(b));
        let level = all.is_some_and(|all| all.height() <= RULE_HEIGHT);
        level || self.are_rules(&areas)
    }

    fn are_rules(&self, areas: &[Rect]) -> bool {
        let long = self.measures.body * RULE_LENGTH;
        groups(areas, TOUCHING)
            .iter()
            .all(|group| group.height() <= RULE_HEIGHT && group.width() >= long)
    }

    /// A framed or ruled listing: straight paths from side to side, and at
    /// least `lines` of code that make no columns.
    pub(super) fn is_listing(
        &self,
        region: Rect,
        band: &[&Mark],
        inside: &[&Run],
        lines: usize,
    ) -> bool {
        let frames = |mark: &&Mark| {
            let straight = mark.kind == Kind::Stroke { straight: true };
            let spans = mark.area.width() >= SPANS * region.width()
                || mark.area.height() >= SPANS * region.height();
            straight && spans
        };
        let code = inside.iter().filter(|run| run.mono >= CODE_LETTERS);
        band.iter().all(frames) && code.count() >= lines && !has_columns(inside)
    }

    /// `band` without the framed listings apart from the rest of it, unless
    /// there is nothing else.
    pub fn without_listings<'b>(&self, band: Vec<&'b Mark>, caption: &Run) -> Vec<&'b Mark> {
        let areas: Vec<Rect> = band.iter().map(|mark| mark.area).collect();
        let mut listings = groups(&areas, self.measures.body * APART);
        listings.retain(|&group| self.is_listing_apart(group, &band, caption));
        let outside = |mark: &&Mark| !listings.iter().any(|&listing| within(listing, mark.area));
        let kept: Vec<&Mark> = band.iter().copied().filter(outside).collect();
        if kept.is_empty() { band } else { kept }
    }

    /// Whether the paths of `band` in `group` are a listing on their own.
    fn is_listing_apart(&self, group: Rect, band: &[&Mark], caption: &Run) -> bool {
        let own: Vec<&Mark> = band
            .iter()
            .copied()
            .filter(|mark| within(group, mark.area))
            .collect();
        let drawn = own.iter().all(|mark| mark.kind != Kind::Image);
        drawn && self.is_listing(group, &own, &self.inside(group, caption), 1)
    }

    /// The runs wholly in `region`, but the caption.
    fn inside(&self, region: Rect, caption: &Run) -> Vec<&Run> {
        let within = |run: &&Run| {
            let across = region.x0 - 1.0 <= run.x0 && run.x1 <= region.x1 + 1.0;
            across && region.y0 <= run.y && run.y <= region.y1 && !std::ptr::eq(*run, caption)
        };
        self.runs.iter().filter(within).collect()
    }
}

fn within(outer: Rect, inner: Rect) -> bool {
    outer.union(inner) == outer
}

/// Whether most rows of `runs` have two runs or more, as a table does.
fn has_columns(runs: &[&Run]) -> bool {
    let mut rows: BTreeMap<i64, usize> = BTreeMap::new();
    for run in runs {
        *rows.entry(run.y.round() as i64).or_default() += 1;
    }
    let split = rows.values().filter(|&&count| count >= 2).count();
    rows.len() >= 2 && split * 2 >= rows.len()
}
