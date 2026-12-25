//! Where the figure of each caption is on its page.

use hayro_interpret::kurbo::Rect;

use super::caption::{PROSE_SHARE, goes_on, is_prose, lines_of_caption, page_margin};
use super::formulas::Formula;
use super::marks::{Mark, marks_of};
use super::measures::Measures;
use super::ornaments::counted;
use super::runs::{Run, runs_of};
use crate::captions::is_caption;
use crate::readers::pdf::glyphs::PageContent;

/// A short run this close to the drawing is a label of it, in body sizes.
const LABEL_GAP: f64 = 0.9;

/// A drawing kept as an image.
pub struct Figure {
    pub region: Rect,
    pub place: Place,
}

/// Where the image of a figure goes in the text.
pub enum Place {
    /// By its caption, whose first glyph starts at `start`.
    Caption { start: (f64, f64), below: bool },
    /// Where the page has it, for a drawing no caption names.
    Height,
    /// Where the page has it: a displayed formula.
    Formula(Formula),
}

/// A page as the rule of the figures reads it.
pub(super) struct Sheet<'a> {
    pub runs: Vec<Run>,
    pub marks: Vec<Mark>,
    pub measures: &'a Measures,
    /// Where the lines of prose of this page start.
    pub margin: f64,
}

/// The figures of `page`, apart from each other: those that meet, as for
/// captions side by side, are one.
pub fn figures_of(page: &PageContent, measures: &Measures) -> Vec<Figure> {
    let runs = runs_of(&page.glyphs);
    if !runs.iter().any(|run| is_caption(&run.text)) {
        return Vec::new();
    }
    let sheet = Sheet::of(page, runs, measures);
    let figures = sheet.captions().filter_map(|caption| sheet.figure(caption));
    figures.fold(Vec::new(), joined)
}

/// `figures` with `new`, which takes in those it meets and stays by its own
/// caption.
pub(super) fn joined(figures: Vec<Figure>, mut new: Figure) -> Vec<Figure> {
    let meets = |old: &Figure| gap(old.region, new.region) <= 0.0;
    let (met, mut apart): (Vec<Figure>, Vec<Figure>) = figures.into_iter().partition(meets);
    for old in met {
        new.region = new.region.union(old.region);
    }
    apart.push(new);
    apart
}

impl<'a> Sheet<'a> {
    pub fn of(page: &PageContent, runs: Vec<Run>, measures: &'a Measures) -> Self {
        Self {
            margin: page_margin(&runs, measures),
            marks: counted(marks_of(page), &runs, measures),
            runs,
            measures,
        }
    }

    /// The runs that name a figure.
    pub fn captions(&self) -> impl Iterator<Item = &Run> {
        let names = |run: &&Run| {
            is_caption(&run.text) && !goes_on(run, &self.runs, self.margin, self.measures)
        };
        self.runs.iter().filter(names)
    }

    fn figure(&self, caption: &Run) -> Option<Figure> {
        let band = self.without_listings(self.band(caption), caption);
        let drawn = band
            .iter()
            .map(|mark| mark.area)
            .reduce(|a, b| a.union(b))?;
        let region = self.grown(drawn, caption)?;
        if self.holds_prose(region) || self.stays(region, &band, caption) {
            return None;
        }
        Some(Figure {
            region,
            place: Place::Caption {
                start: caption.start,
                below: drawn.y0 >= caption.y,
            },
        })
    }

    /// `region` grown over the labels next to it and over the runs its edge
    /// would cut, until there is none left; `None` when it would cut a line
    /// of prose.
    fn grown(&self, mut region: Rect, caption: &Run) -> Option<Rect> {
        let own = lines_of_caption(caption, &self.runs);
        loop {
            let before = region;
            let others = self.runs.iter().filter(|run| !own.contains(&run.start));
            for run in others {
                region = self.widened(region, run, caption)?;
            }
            if region == before {
                return Some(region);
            }
        }
    }

    /// `region` with `run` too, when it is to be taken.
    fn widened(&self, region: Rect, run: &Run, caption: &Run) -> Option<Rect> {
        let cut = cuts(region, run);
        if cut && is_prose(run, self.margin, self.measures) {
            return None;
        }
        let take = cut || self.is_label(region, run, caption);
        Some(if take {
            region.union(box_of(run))
        } else {
            region
        })
    }

    fn is_label(&self, region: Rect, run: &Run, caption: &Run) -> bool {
        let found = box_of(run);
        let short = run.width() < self.measures.prose_width * PROSE_SHARE;
        let near = gap(region, found) <= self.measures.body * LABEL_GAP;
        let beside_caption = found.y0 < caption.y && caption.y < found.y1;
        let text = is_caption(&run.text) || is_prose(run, self.margin, self.measures);
        short && near && !beside_caption && !text
    }

    fn holds_prose(&self, region: Rect) -> bool {
        self.prose().any(|y| region.y0 < y && y < region.y1)
    }
}

/// Where the letters of `run` are.
pub(super) fn box_of(run: &Run) -> Rect {
    Rect::new(
        run.x0,
        run.y - run.size * 0.8,
        run.x1,
        run.y + run.size * 0.25,
    )
}

/// The blank between two boxes, the larger of the two directions.
pub(super) fn gap(a: Rect, b: Rect) -> f64 {
    let across = (a.x0 - b.x1).max(b.x0 - a.x1);
    let down = (a.y0 - b.y1).max(b.y0 - a.y1);
    across.max(down).max(0.0)
}

/// Whether the left or right edge of `region` runs through `run`.
pub(super) fn cuts(region: Rect, run: &Run) -> bool {
    let middle = run.y - run.size * 0.3;
    let level = region.y0 <= middle && middle <= region.y1;
    let over = run.x0 < region.x1 - 1.0 && run.x1 > region.x0 + 1.0;
    let out = run.x0 < region.x0 - 1.0 || run.x1 > region.x1 + 1.0;
    level && over && out
}
