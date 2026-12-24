//! Lines grouped into the blocks of the document model.

use super::code::{self, code_block, first_visible, is_code};
use super::continuation::{Paragraph, ProseMeasures, start_of, starts_indented};
use super::fonts::Style;
use super::glyphs::PageContent;
use super::headings::{Headings, key};
use super::images::PageImage;
use super::inlines::{Piece, inlines_of, push, unbold_whole, uncode_whole};
use super::lines::{Line, lines_of};
use super::lists::{Item, Marker, Part, group, marker_of, strip_marker, text_start};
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
    /// Where a line of the paragraph may start: its leftmost line, or the
    /// text of its item.
    margin: f64,
    /// The font size of its first line, kept since reading it scans the
    /// whole line.
    size: f64,
    /// Its first line was set in from the paragraph above.
    indented: bool,
}

impl Group {
    fn glyph_count(&self) -> usize {
        self.lines.iter().map(Line::glyph_count).sum()
    }

    fn paragraph(&self) -> Paragraph<'_> {
        Paragraph {
            lines: &self.lines,
            margin: self.margin,
            size: self.size,
            item: self.marker.is_some(),
            indented: self.indented,
        }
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
    let prose = ProseMeasures::of(&lines);
    let mut blocks = Vec::new();
    for (i, (lines, images)) in lines.into_iter().zip(images).enumerate() {
        if i > 0 {
            blocks.push(Block::PageBreak);
        }
        blocks.extend(page_blocks(lines, images, &headings, &prose));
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
fn page_blocks(
    lines: Vec<Line>,
    images: Vec<PageImage>,
    headings: &Headings,
    prose: &ProseMeasures,
) -> Vec<Block> {
    let mut images = images.into_iter().peekable();
    let mut parts: Vec<Part> = drawn_by(&mut images, 0).collect();
    let mut drawn = 0;
    for group in groups_of(lines, headings, prose) {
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
fn groups_of(lines: Vec<Line>, headings: &Headings, prose: &ProseMeasures) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let mut lines = lines.into_iter().peekable();
    while let Some(line) = lines.next() {
        let next = lines.peek();
        // A code line that starts like a list item is still code.
        let code = is_code_line(&line, headings);
        let marker = marker_at_start(&line).filter(|_| !code);
        match groups.last_mut() {
            Some(group) if marker.is_none() && takes(group, &line, next, headings, prose) => {
                add(group, line);
            }
            _ => {
                let above = groups.last().filter(|group| is_body(group, headings));
                groups.push(group_from(line, marker, code, above));
            }
        }
    }
    groups
}

/// Whether `group` is prose that is not a heading.
fn is_body(group: &Group, headings: &Headings) -> bool {
    !group.code && headings.level(group.size).is_none()
}

/// The group that `line` starts below the `above` one, a group of prose.
fn group_from(line: Line, marker: Option<Marker>, code: bool, above: Option<&Group>) -> Group {
    let indented = above.is_some_and(|group| starts_indented(&group.paragraph(), &line));
    let margin = marker
        .as_ref()
        .map_or(start_of(&line), |_| text_start(&line));
    Group {
        code,
        size: line.size(),
        lines: vec![line],
        marker,
        margin,
        indented,
    }
}

fn add(group: &mut Group, line: Line) {
    if group.marker.is_none() {
        group.margin = group.margin.min(start_of(&line));
    }
    group.lines.push(line);
}

/// Whether `line` goes into `group`; code and prose never share one, but
/// for a code line that only carries on a sentence.
fn takes(
    group: &Group,
    line: &Line,
    next: Option<&Line>,
    headings: &Headings,
    prose: &ProseMeasures,
) -> bool {
    if group.code {
        return code::continues(&group.lines, line);
    }
    let paragraph = group.paragraph();
    let body = headings.level(group.size).is_none();
    if !is_code_line(line, headings) {
        return continues(group, line) && !(body && prose.opens_paragraph(&paragraph, line));
    }
    body && prose.wraps(&paragraph, line, next)
}

/// Whether `line` is read as code: a line of heading size stays a heading.
fn is_code_line(line: &Line, headings: &Headings) -> bool {
    is_code(line) && headings.level(line.size()).is_none()
}

fn marker_at_start(line: &Line) -> Option<Marker> {
    marker_of(&line.pieces().first()?.text)
}

/// Whether `line` goes on the block of `group`: the size of its first
/// line, and close below its last one.
fn continues(group: &Group, line: &Line) -> bool {
    let Some(last) = group.lines.last() else {
        return false;
    };
    let (gap, size) = (line.y() - last.y(), group.size);
    key(line.size()) == key(size) && gap > 0.0 && gap <= size * PARAGRAPH_GAP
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
    match headings.level(group.size) {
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
