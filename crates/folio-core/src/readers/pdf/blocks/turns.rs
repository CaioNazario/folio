//! What a page turn splits in a book, joined back (spec 08, "Texto
//! corrido"): the last group of a page takes the lines of the first one of
//! the next. Only that group is held from one page to the next.

mod joins;
mod margins;
mod place;

use std::collections::VecDeque;
use std::iter::Peekable;
use std::vec::IntoIter;

pub(super) use joins::Rules;
pub(super) use margins::Margins;

use super::super::hyphens::Vocabulary;
use super::super::images::PageImage;
use super::super::lists::{Numbering, Part, group};
use super::{Group, drawn_by, part_of};
use crate::model::Block;
use place::Shift;

/// The pages of a document, put together one at a time.
pub(super) struct Pages<'a> {
    rules: Rules<'a>,
    vocabulary: Option<&'a Vocabulary>,
    margins: Margins,
    parts: Vec<Part>,
    /// The last group read, which the next page may go on with.
    held: Option<Group>,
    /// The page the held group started on.
    origin: usize,
}

impl<'a> Pages<'a> {
    pub fn new(rules: Rules<'a>, vocabulary: Option<&'a Vocabulary>, margins: Margins) -> Self {
        Self {
            rules,
            vocabulary,
            margins,
            parts: Vec::new(),
            held: None,
            origin: 0,
        }
    }

    /// Adds the next page, in content order: an image comes after the block
    /// whose text the page drew before it. The page break goes before a
    /// block that crosses it.
    pub fn add(&mut self, page: usize, groups: Vec<Group>, images: Vec<PageImage>) {
        let mut images = images.into_iter().peekable();
        let before: Vec<Part> = drawn_by(&mut images, 0).collect();
        let mut groups = VecDeque::from(groups);
        // An image drawn above the text of the page stays between the two.
        let joined = before.is_empty().then(|| self.absorb(page, &mut groups));
        let joined = joined.flatten();
        self.turn(page, joined.is_some());
        before.into_iter().for_each(|part| self.emit(part));
        self.hold(page, groups, images, joined.unwrap_or(0));
    }

    /// Ends the page before `page`: the held group too, unless it was
    /// `joined`, and then the break goes before it.
    fn turn(&mut self, page: usize, joined: bool) {
        if !joined {
            self.release();
        }
        if page > 0 {
            self.parts.push(Part::Block(Block::PageBreak));
        }
    }

    /// Adds what is left of a page that had `drawn` glyphs joined, and holds
    /// its last group.
    fn hold(
        &mut self,
        page: usize,
        groups: VecDeque<Group>,
        mut images: Peekable<IntoIter<PageImage>>,
        mut drawn: usize,
    ) {
        drawn_by(&mut images, drawn).for_each(|part| self.emit(part));
        for group in groups {
            drawn += group.glyph_count();
            self.release();
            (self.held, self.origin) = (Some(group), page);
            drawn_by(&mut images, drawn).for_each(|part| self.emit(part));
        }
    }

    pub fn finish(mut self) -> Vec<Block> {
        self.release();
        // Only a book has a vocabulary.
        let numbering = self
            .vocabulary
            .map_or(Numbering::ByFirstItem, |_| Numbering::AsPrinted);
        group(self.parts, numbering)
    }

    /// Moves into the held group what goes on with it at the start of
    /// `groups`, and says how many glyphs that had. Only a book, which has a
    /// vocabulary, joins what a page turn splits.
    fn absorb(&mut self, page: usize, groups: &mut VecDeque<Group>) -> Option<usize> {
        self.vocabulary?;
        let dx = self.margins.shift(page, self.origin);
        let held = self.held.as_mut()?;
        let first = groups
            .front()
            .filter(|first| !self.rules.barred(held, first))?;
        let leading = self.rules.prose.leading(held.size);
        let shift = Shift::below(&held.lines, &first.lines, dx, leading);
        let carried = self.rules.carries(held, first, groups.get(1), shift);
        if !carried && !self.rules.joins(held, first, shift) {
            return None;
        }
        let mut glyphs = take(held, groups.pop_front()?, shift);
        let follows = |next: &Group| carried && self.rules.follows(held, next, shift);
        if groups.front().is_some_and(follows) {
            glyphs += take(held, groups.pop_front()?, shift);
        }
        Some(glyphs)
    }

    fn emit(&mut self, part: Part) {
        self.release();
        self.parts.push(part);
    }

    fn release(&mut self) {
        if let Some(group) = self.held.take() {
            let part = part_of(group, self.rules.headings, self.vocabulary);
            self.parts.push(part);
        }
    }
}

/// Moves the lines of `next` into `held`, and says how many glyphs it had.
fn take(held: &mut Group, next: Group, shift: Shift) -> usize {
    let glyphs = next.glyph_count();
    for mut line in next.lines {
        shift.apply(&mut line);
        held.lines.push(line);
    }
    glyphs
}

#[cfg(test)]
mod tests;
