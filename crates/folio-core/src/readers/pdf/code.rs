//! Lines set in a monospaced font, read as code blocks (spec 07, "Código
//! no PDF").

use super::glyphs::Glyph;
use super::headings::key;
use super::lines::Line;
use super::mono::declared;
use crate::model::Block;

/// Code lines this many font sizes apart still share a block: blank lines
/// are part of the code.
const BLOCK_GAP: f64 = 3.2;

/// More spaces than this in one line, or a wider gap between lines, are no
/// alignment of code, and writing them out could take all the memory.
const MAX_SPACES: usize = 500;

/// With fewer distances than this, the median says little and the width
/// of the font is used.
const MIN_SAMPLES: usize = 3;

/// Whether `line` is code: its first visible glyph is monospaced, and no
/// ASCII letter or digit of it is in another font, as the page number of an
/// index entry is.
pub fn is_code(line: &Line) -> bool {
    first_visible(line).is_some_and(|glyph| glyph.mono) && !line.glyphs().iter().any(is_prose)
}

/// Whether `glyph` writes an ASCII letter or digit in a proportional font.
fn is_prose(glyph: &Glyph) -> bool {
    !glyph.mono && glyph.text.chars().any(|c| c.is_ascii_alphanumeric())
}

/// Whether `line` goes on the code block of `lines`: a line of spaces, or
/// a code line of the same size below its last written one.
pub fn continues(lines: &[Line], line: &Line) -> bool {
    let Some(first) = first_visible(line) else {
        return true;
    };
    let size = |line: &Line| first_visible(line).map(|glyph| key(glyph.size));
    let last = lines.iter().rfind(|line| first_visible(line).is_some());
    is_code(line)
        && last.is_some_and(|last| {
            let gap = line.y() - last.y();
            size(line) == size(last) && gap > 0.0 && gap <= first.size * BLOCK_GAP
        })
}

pub fn first_visible(line: &Line) -> Option<&Glyph> {
    line.glyphs().iter().find(|glyph| is_visible(glyph))
}

fn is_visible(glyph: &Glyph) -> bool {
    !glyph.text.trim().is_empty()
}

fn is_visible_ascii(glyph: &Glyph) -> bool {
    glyph.text.chars().all(|c| c.is_ascii_graphic()) && is_visible(glyph)
}

/// The code block of `lines`, laid out by where their glyphs are.
pub fn code_block(lines: &[Line]) -> Block {
    // Lines of spaces say nothing: the gaps between the others count the
    // empty lines.
    let written = lines.iter().filter(|line| first_visible(line).is_some());
    let lines: Vec<&Line> = written.collect();
    let lines = lines.as_slice();
    let width = character_width(lines);
    let margin = margin_of(lines);
    let leading = leading_of(lines);
    let mut text = line_text(lines[0], margin, width);
    for pair in lines.windows(2) {
        let breaks = columns(pair[1].y() - pair[0].y(), leading).max(1);
        text.push_str(&"\n".repeat(breaks));
        text.push_str(&line_text(pair[1], margin, width));
    }
    Block::Code {
        language: None,
        text,
    }
}

/// The distance from one line of the block to the next: the lower quartile,
/// which the gaps left by blank lines do not reach.
fn leading_of(lines: &[&Line]) -> f64 {
    let mut gaps: Vec<f64> = lines.windows(2).map(|p| p[1].y() - p[0].y()).collect();
    gaps.sort_by(f64::total_cmp);
    let quartile = gaps.get(gaps.len() / 4).copied().unwrap_or_default();
    // Baselines move up to half a size inside one line, so two lines may
    // seem almost none apart.
    let size = lines.first().and_then(|line| first_visible(line));
    quartile.max(size.map_or(0.0, |glyph| glyph.size * 0.5))
}

/// The width of one character: the median distance between neighbour
/// glyphs. Measured, since some books squeeze their code.
fn character_width(lines: &[&Line]) -> f64 {
    let mut samples: Vec<f64> = lines.iter().flat_map(|line| distances(line)).collect();
    if samples.len() < MIN_SAMPLES {
        return lines
            .iter()
            .find_map(|line| font_width(line))
            .unwrap_or_default();
    }
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}

/// The distances between the neighbour glyphs of `line` that are both
/// visible and monospaced, and close enough to have no gap between them.
/// Only an ASCII glyph is sure to take one column: an ideograph takes two.
fn distances(line: &Line) -> impl Iterator<Item = f64> {
    let pairs = line.glyphs().windows(2);
    pairs
        .filter(|pair| pair.iter().all(|g| is_visible(g) && g.mono))
        .filter(|pair| is_visible_ascii(&pair[0]))
        .filter_map(|pair| {
            let distance = pair[1].x - pair[0].x;
            (distance > 0.0 && distance < widest_step(&pair[0])).then_some(distance)
        })
}

/// The distance from `glyph` to the next one from which there is a gap
/// between them: half a column too many, or one em without widths.
fn widest_step(glyph: &Glyph) -> f64 {
    declared(glyph.advance).map_or(glyph.em, |_| page_width(glyph) * 1.5)
}

/// The width on the page of a character of `line`, from its first monospaced
/// glyph whose font declares widths.
fn font_width(line: &Line) -> Option<f64> {
    let glyphs = line.glyphs().iter();
    let mut mono = glyphs.filter(|glyph| glyph.mono && is_visible(glyph));
    mono.find(|glyph| declared(glyph.advance).is_some())
        .map(page_width)
}

/// The left margin of a block: where its leftmost line starts.
fn margin_of(lines: &[&Line]) -> f64 {
    let starts = lines
        .iter()
        .filter_map(|line| first_visible(line))
        .map(|glyph| glyph.x);
    starts.fold(f64::INFINITY, f64::min)
}

/// The text of `line`, with the spaces that put each glyph in its column.
fn line_text(line: &Line, margin: f64, width: f64) -> String {
    let mut text = String::new();
    let mut end = margin;
    let (mut spaced, mut padded) = (false, 0);
    for glyph in line.glyphs() {
        if !is_visible(glyph) {
            spaced = !text.is_empty();
            continue;
        }
        // A drawn space may be narrower than half a column.
        let gap = columns(glyph.x - end, width).max(usize::from(spaced));
        let spaces = within_line(gap, padded);
        padded += spaces;
        text.push_str(&" ".repeat(spaces));
        text.extend(as_code(&glyph.text));
        (end, spaced) = (end_of(glyph, end, width), false);
    }
    text
}

/// The `spaces` to write in a line that already has `padded` of them: a run
/// that would not fit becomes one, so a few bytes of PDF cannot write
/// gigabytes.
fn within_line(spaces: usize, padded: usize) -> usize {
    if spaces > 1 && padded + spaces > MAX_SPACES {
        return 1;
    }
    spaces
}

/// The text of a glyph drawn as code: a soft hyphen the page draws is a
/// hyphen.
pub fn as_code(drawn: &str) -> impl Iterator<Item = char> {
    drawn.chars().map(|c| if c == '\u{ad}' { '-' } else { c })
}

/// How many steps of `width` fit in `gap`, never less than none. A broken
/// or hostile PDF, with a glyph far away or no width, gets one.
fn columns(gap: f64, width: f64) -> usize {
    if gap <= 0.0 {
        return 0;
    }
    let steps = (gap / width).round();
    if !steps.is_finite() || steps > MAX_SPACES as f64 {
        return 1;
    }
    steps as usize
}

/// The width `glyph` takes on the page, however the font is squeezed.
fn page_width(glyph: &Glyph) -> f64 {
    glyph.end - glyph.x
}

/// Where the line ends on the grid of the block once `glyph` is drawn after
/// `end`; a monospaced glyph may take more than one column, as an ideograph
/// does. A combining mark is drawn over another glyph and only moves the end
/// forward, past the gap already written before it: to where it ends if the
/// font declares its width, since a made up one would hide the next space.
fn end_of(glyph: &Glyph, end: f64, width: f64) -> f64 {
    if glyph.text.chars().all(is_combining_mark) {
        let reached = declared(glyph.advance).map_or(glyph.x, |_| glyph.end);
        return end.max(reached);
    }
    // Without a width there is no grid to put the glyph on.
    if !glyph.mono || width <= 0.0 {
        return glyph.end;
    }
    glyph.x + (page_width(glyph) / width).round().max(1.0) * width
}

fn is_combining_mark(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

#[cfg(test)]
mod tests;
