//! Whether the first group of a page goes on with the last one of the page
//! before.

use super::super::super::code::first_visible;
use super::super::super::continuation::{ProseMeasures, closes_sentence, last_visible, start_of};
use super::super::super::headings::{Headings, key};
use super::super::super::lines::Line;
use super::super::super::running::has_dot_leader;
use super::super::{Group, takes};
use super::place::Shift;

/// The narrowest column of a book, in font sizes: a title stays below it.
const COLUMN: f64 = 15.0;
/// A line this many points off the text of an item is still on it.
const ITEM_SLACK: f64 = 1.0;

/// What tells whether a sentence or a listing goes on.
#[derive(Clone, Copy)]
pub struct Rules<'a> {
    pub headings: &'a Headings,
    pub prose: &'a ProseMeasures,
}

impl Rules<'_> {
    /// Whether nothing joins `next` to `held`: a heading, or an entry of a
    /// printed table of contents.
    pub fn barred(self, held: &Group, next: &Group) -> bool {
        let heading = self.headings.level(held.size).is_some();
        heading || is_contents(held.lines.last()) || is_contents(next.lines.first())
    }

    /// Whether `next`, moved by `shift`, goes on with `held`.
    pub fn joins(self, held: &Group, next: &Group, shift: Shift) -> bool {
        if key(held.size) != key(next.size) {
            return false;
        }
        if held.code {
            return next.code;
        }
        if next.code {
            return false;
        }
        let item_or_prose = next.marker.is_none() && on_item_text(held, next, shift.dx);
        item_or_prose && self.leaves_open(held, next)
    }

    /// Whether `next` is a lone line of code that only carries on the
    /// sentence of `held`; `after` is the group below it.
    pub fn carries(self, held: &Group, next: &Group, after: Option<&Group>, shift: Shift) -> bool {
        let [line] = next.lines.as_slice() else {
            return false;
        };
        if held.code || !next.code || !(is_open(held) && self.is_full(held)) {
            return false;
        }
        let after = after.and_then(|group| group.lines.first());
        let after = after.map(|line| shift.moved(line));
        let paragraph = held.paragraph();
        let line = shift.moved(line);
        self.prose.wraps(&paragraph, &line, after.as_ref())
    }

    /// Whether `next`, below a word of code carried over, still belongs to
    /// the paragraph of `held`.
    pub fn follows(self, held: &Group, next: &Group, shift: Shift) -> bool {
        let first = next.lines.first().map(|line| shift.moved(line));
        let plain = next.marker.is_none() && !next.code;
        let open = plain && !self.barred(held, next);
        open && first.is_some_and(|line| takes(held, &line, None, self.headings, self.prose))
    }

    /// Whether the sentence of `held` is open and `next` reads as its
    /// sequel.
    fn leaves_open(self, held: &Group, next: &Group) -> bool {
        is_open(held) && (starts_lowercase(next) || self.is_full(held))
    }

    /// Whether the last line of `held` is full. A document of short lines
    /// has no width to tell by, so it also takes the width of a column.
    fn is_full(self, held: &Group) -> bool {
        let end = held.lines.last().and_then(last_visible);
        let wide = end.is_some_and(|glyph| glyph.end - held.margin >= held.size * COLUMN);
        wide && self.prose.runs_on(&held.paragraph())
    }
}

fn is_open(held: &Group) -> bool {
    held.lines.last().is_some_and(|line| !closes_sentence(line))
}

/// Whether `line` is an entry of a printed table of contents.
fn is_contents(line: Option<&Line>) -> bool {
    let pieces = line.map(Line::pieces).unwrap_or_default();
    let text: String = pieces.iter().map(|piece| piece.text.as_str()).collect();
    has_dot_leader(&text)
}

/// Whether `next`, moved `dx` across, starts where the text of the item
/// `held` does; what is no item takes it anywhere.
fn on_item_text(held: &Group, next: &Group, dx: f64) -> bool {
    let start = next.lines.first().map(start_of);
    held.marker.is_none() || start.is_some_and(|x| (x + dx - held.margin).abs() <= ITEM_SLACK)
}

fn starts_lowercase(group: &Group) -> bool {
    let first = group.lines.first().and_then(first_visible);
    first.is_some_and(|glyph| glyph.text.starts_with(char::is_lowercase))
}
