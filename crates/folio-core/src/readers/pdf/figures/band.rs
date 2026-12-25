//! What is drawn where the figure of a caption may be: above it, below it,
//! or beside a caption in the outer margin.

use std::ops::RangeInclusive;

use super::caption::is_prose;
use super::marks::Mark;
use super::region::Sheet;
use super::runs::Run;

/// How far above its caption a drawing ends at least, in body sizes.
const ABOVE_CAPTION: f64 = 0.3;
/// How far below its baseline prose may still be next to a caption, in body
/// sizes, and not bound the drawing below it.
const CAPTION_LINES: f64 = 3.0;

impl Sheet<'_> {
    /// What is drawn between `caption` and the nearest prose or caption
    /// above it; below it when there is nothing above.
    pub fn band(&self, caption: &Run) -> Vec<&Mark> {
        let body = self.measures.body;
        let (y, top) = (caption.y, self.top(caption));
        let beside = self.beside(caption, top);
        if !beside.is_empty() {
            return beside;
        }
        let above = self.between(top..=y - body * ABOVE_CAPTION);
        if !above.is_empty() {
            return above;
        }
        self.between(y..=self.bottom(caption) - body * 0.5)
    }

    fn between(&self, span: RangeInclusive<f64>) -> Vec<&Mark> {
        let inside = |mark: &&Mark| mark.area.y0 >= *span.start() && mark.area.y1 <= *span.end();
        self.marks.iter().filter(inside).collect()
    }

    /// For a caption in the outer margin, what is between the prose above
    /// and the prose below it.
    fn beside(&self, caption: &Run, top: f64) -> Vec<&Mark> {
        let body = self.measures.body;
        let column = self.margin - body..=self.margin + self.measures.prose_width;
        if caption.x1 >= *column.start() && caption.x0 <= *column.end() {
            return Vec::new();
        }
        let below = self.prose().filter(|&y| y > caption.y + body * 0.5);
        self.between(top..=below.fold(f64::INFINITY, f64::min))
    }

    /// The baselines of the lines of prose.
    pub fn prose(&self) -> impl Iterator<Item = f64> + '_ {
        let prose = |run: &&Run| is_prose(run, self.margin, self.measures);
        self.runs.iter().filter(prose).map(|run| run.y)
    }

    fn top(&self, caption: &Run) -> f64 {
        let highest = caption.y - self.measures.body;
        let found = self
            .prose()
            .chain(self.captions().map(|run| run.y))
            .filter(|&y| y < highest);
        found.fold(0.0, f64::max) - 1.0
    }

    fn bottom(&self, caption: &Run) -> f64 {
        let body = self.measures.body;
        let prose = self
            .prose()
            .filter(|&y| y > caption.y + body * CAPTION_LINES);
        let captions = self
            .captions()
            .map(|run| run.y)
            .filter(|&y| y > caption.y + body);
        prose.chain(captions).fold(f64::INFINITY, f64::min)
    }
}
