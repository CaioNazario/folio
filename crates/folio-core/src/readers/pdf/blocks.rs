//! Lines grouped into the blocks of the document model.

use super::code::{self, code_block, first_visible, is_code};
use super::fonts::Style;
use super::glyphs::PageContent;
use super::headings::{Headings, key};
use super::images::PageImage;
use super::inlines::{Piece, inlines_of, push, unbold_whole, uncode_whole};
use super::lines::{Line, lines_of};
use super::lists::{Item, Marker, Part, group, marker_of, strip_marker};
use super::mono::mark_mono;
use super::typography::typography_of;
use crate::model::{Block, Typography};
use std::iter::{self, Peekable};
use std::vec;

/// Baselines farther apart than this share of the font size (1.5 times
/// the usual leading of 1.2) start a new paragraph.
const PARAGRAPH_GAP: f64 = 1.8;

/// Lines that make one block, or one list item when the first line
/// starts with a marker.
struct Group {
    lines: Vec<Line>,
    marker: Option<Marker>,
    /// A code block: it has no marker and its first line is code.
    code: bool,
}

impl Group {
    fn glyph_count(&self) -> usize {
        self.lines.iter().map(Line::glyph_count).sum()
    }
}

/// The blocks of the lines of each page, in order, with a page break
/// between pages, and the typography of the document.
pub fn blocks_of(mut pages: Vec<PageContent>) -> (Vec<Block>, Typography) {
    mark_mono(&mut pages);
    let (lines, images): (Vec<_>, Vec<_>) = pages
        .into_iter()
        .map(|page| (lines_of(page.glyphs), page.images))
        .unzip();
    let headings = Headings::of(&lines);
    let typography = typography_of(&lines, &headings);
    let mut blocks = Vec::new();
    for (i, (lines, images)) in lines.into_iter().zip(images).enumerate() {
        if i > 0 {
            blocks.push(Block::PageBreak);
        }
        blocks.extend(page_blocks(lines, images, &headings));
    }
    (blocks, typography)
}

fn image_block(image: PageImage) -> Block {
    Block::Image {
        bytes: image.bytes,
        mime: image.mime.to_string(),
        alt: String::new(),
    }
}

/// The blocks of the `lines` and `images` of one page, in content order:
/// an image comes after the block whose text the page drew before it.
fn page_blocks(lines: Vec<Line>, images: Vec<PageImage>, headings: &Headings) -> Vec<Block> {
    let mut images = images.into_iter().peekable();
    let mut parts: Vec<Part> = drawn_by(&mut images, 0).collect();
    let mut drawn = 0;
    for group in groups_of(lines, headings) {
        drawn += group.glyph_count();
        parts.push(part_of(group, headings));
        parts.extend(drawn_by(&mut images, drawn));
    }
    group(parts)
}

/// The next of `images` that the page drew by its `glyphs`-th glyph.
fn drawn_by(
    images: &mut Peekable<vec::IntoIter<PageImage>>,
    glyphs: usize,
) -> impl Iterator<Item = Part> + '_ {
    iter::from_fn(move || images.next_if(|image| image.after <= glyphs))
        .map(|image| Part::Block(image_block(image)))
}

/// `lines` split where a block ends; a marker always starts a new one.
/// Only prose has markers.
fn groups_of(lines: Vec<Line>, headings: &Headings) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for line in lines {
        // A code line that starts like a list item is still code.
        let code = is_code_line(&line, headings);
        let marker = marker_at_start(&line).filter(|_| !code);
        match groups.last_mut() {
            Some(group) if marker.is_none() && takes(group, &line, headings) => {
                group.lines.push(line);
            }
            _ => groups.push(group_from(line, marker, code)),
        }
    }
    groups
}

fn group_from(line: Line, marker: Option<Marker>, code: bool) -> Group {
    Group {
        code,
        lines: vec![line],
        marker,
    }
}

/// Whether `line` goes into `group`; code and prose never share one.
fn takes(group: &Group, line: &Line, headings: &Headings) -> bool {
    if group.code {
        return code::continues(&group.lines, line);
    }
    !is_code_line(line, headings) && continues(&group.lines, line)
}

/// Whether `line` is read as code: a line of heading size stays a heading.
fn is_code_line(line: &Line, headings: &Headings) -> bool {
    is_code(line) && headings.level(line.size()).is_none()
}

fn marker_at_start(line: &Line) -> Option<Marker> {
    marker_of(&line.pieces().first()?.text)
}

/// Whether `line` goes on the block of `group`: same size, and close
/// below its last line.
fn continues(group: &[Line], line: &Line) -> bool {
    group.last().is_some_and(|last| {
        let gap = line.y() - last.y();
        key(line.size()) == key(last.size()) && gap > 0.0 && gap <= last.size() * PARAGRAPH_GAP
    })
}

/// The code block, heading, paragraph or list item of `group`.
fn part_of(group: Group, headings: &Headings) -> Part {
    if group.code {
        return Part::Block(code_of(&group.lines));
    }
    let pieces = joined(&group.lines);
    if let Some(marker) = group.marker {
        let item = Block::Paragraph(inlines_of(strip_marker(pieces)));
        return Part::Item(Item {
            ordered: marker.ordered,
            indent: group.lines[0].x(),
            blocks: vec![item],
        });
    }
    match headings.level(group.lines[0].size()) {
        Some(level) => Part::Block(Block::Heading {
            level,
            content: inlines_of(uncode_whole(unbold_whole(pieces))),
        }),
        None => Part::Block(Block::Paragraph(inlines_of(pieces))),
    }
}

/// The code block of `lines`; a lone word, as a figure label or a file
/// name, is a paragraph with inline code instead.
fn code_of(lines: &[Line]) -> Block {
    match code_block(lines) {
        Block::Code { text, .. } if !text.contains([' ', '\n']) => lone_word(lines, &text),
        block => block,
    }
}

/// A paragraph with `word` as inline code, in the emphasis it is drawn in.
fn lone_word(lines: &[Line], word: &str) -> Block {
    let drawn = lines.iter().find_map(first_visible);
    let style = Style {
        code: true,
        ..drawn.map(|glyph| glyph.face.style).unwrap_or_default()
    };
    let mut pieces = Vec::new();
    push(&mut pieces, style, word);
    Block::Paragraph(inlines_of(pieces))
}

/// The pieces of `lines`, joined by a plain space where one is missing.
fn joined(lines: &[Line]) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for line in lines {
        let next = line.pieces();
        if pieces.last().is_some_and(|last| wants_space(last, &next)) {
            push(&mut pieces, Style::default(), " ");
        }
        for piece in next {
            push(&mut pieces, piece.style, &piece.text);
        }
    }
    pieces
}

/// Whether a space goes between `last` and the `next` line: none after a
/// space, nor after a hyphen, unless it ends code and prose follows.
fn wants_space(last: &Piece, next: &[Piece]) -> bool {
    if last.text.ends_with(' ') {
        return false;
    }
    let code_ends = last.style.code && !next.first().is_some_and(|piece| piece.style.code);
    !last.text.ends_with('-') || code_ends
}
