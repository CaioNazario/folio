//! Glyphs joined into lines of text, with a space where words stand apart.

use std::collections::BTreeMap;

use super::code::{as_code, first_visible, is_code};
use super::fonts::Style;
use super::glyphs::Glyph;
use super::headings::key;
use super::inlines::{Piece, push};

/// A gap wider than this share of the em separates two words.
const WORD_GAP: f64 = 0.15;
/// A baseline that moves more than this share of the font size starts a
/// new line.
const LINE_SHIFT: f64 = 0.5;
/// A distance within this share of the em is no room at all.
const NO_ROOM: f64 = 0.05;

/// Glyphs that share a baseline, in content order. Never empty.
#[derive(Debug, Clone)]
pub struct Line {
    glyphs: Vec<Glyph>,
}

impl Line {
    /// Where the line starts, from the left of the page.
    pub fn x(&self) -> f64 {
        self.glyphs[0].x
    }

    /// The baseline, from the top of the page.
    pub fn y(&self) -> f64 {
        self.glyphs[0].y
    }

    /// The size of its first visible glyph in a line of code, or when that
    /// is a letter outside the code font. Otherwise, in a line with such a
    /// letter, the size most letters and digits outside the code font have,
    /// since bullets, icons, note numbers and code may be set in another
    /// one. A space may be set in another too, so it never counts.
    pub fn size(&self) -> f64 {
        let first = first_visible(self);
        let glyph = self.glyph_of_the_prose().filter(|_| !is_code(self));
        glyph.or(first).unwrap_or(&self.glyphs[0]).size
    }

    /// The glyph that gives the size of the prose, in a line that has any.
    fn glyph_of_the_prose(&self) -> Option<&Glyph> {
        let leading = first_visible(self).filter(|glyph| is_prose_letter(glyph));
        let lettered = || self.glyphs.iter().any(is_prose_letter);
        leading.or_else(|| lettered().then(|| self.of_the_prose_size()).flatten())
    }

    /// A glyph of the size most prose glyphs have; of a tie, the biggest.
    fn of_the_prose_size(&self) -> Option<&Glyph> {
        let mut sizes: BTreeMap<i64, (usize, &Glyph)> = BTreeMap::new();
        for glyph in self.glyphs.iter().filter(|glyph| is_prose(glyph)) {
            sizes.entry(key(glyph.size)).or_insert((0, glyph)).0 += 1;
        }
        let most = sizes.into_values().max_by_key(|&(count, _)| count);
        most.map(|(_, glyph)| glyph)
    }

    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }

    /// Moves the whole line by `dx` across and `dy` down the page.
    pub fn shift(&mut self, dx: f64, dy: f64) {
        for glyph in &mut self.glyphs {
            glyph.x += dx;
            glyph.end += dx;
            glyph.y += dy;
        }
    }

    pub fn into_glyphs(self) -> Vec<Glyph> {
        self.glyphs
    }

    pub fn glyph_count(&self) -> usize {
        self.glyphs.len()
    }

    /// The text of the line in styled pieces, with a space wherever a
    /// gap separates words that have no space glyph between them.
    pub fn pieces(&self) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let mut previous: Option<&Glyph> = None;
        for glyph in self.shown_glyphs() {
            let gap = previous.filter(|previous| is_word_gap(previous, glyph));
            let spaced = pieces.last().is_some_and(|p: &Piece| p.text.ends_with(' '));
            if let Some(previous) = gap.filter(|_| !spaced) {
                push(&mut pieces, previous.face.style, " ");
            }
            let (style, text) = piece_of(glyph);
            push(&mut pieces, style, &text);
            previous = Some(glyph);
        }
        pieces
    }

    /// The glyphs that show in the text: all but the spaces that take no
    /// room.
    fn shown_glyphs(&self) -> impl Iterator<Item = &Glyph> {
        let nexts = self.glyphs.iter().skip(1).map(Some).chain([None]);
        let pairs = self.glyphs.iter().zip(nexts);
        pairs.filter_map(|(glyph, next)| (!takes_no_room(glyph, next)).then_some(glyph))
    }
}

/// Whether `glyph` is a space that the `next` one is written over, as some
/// PDFs leave inside a word. Only a font that gives the space a width can
/// say so: without one, the end of a glyph is a guess. A space that does
/// not move across the page is in turned text, where glyphs share their x.
fn takes_no_room(glyph: &Glyph, next: Option<&Glyph>) -> bool {
    let room = glyph.em * NO_ROOM;
    let goes_across = glyph.advance.is_some() && glyph.end - glyph.x > room;
    let written_over = |next: &Glyph| (next.x - glyph.x).abs() < room;
    glyph.text.trim().is_empty() && goes_across && next.is_some_and(written_over)
}

/// The style and text of a glyph; one in a monospaced font is code.
fn piece_of(glyph: &Glyph) -> (Style, String) {
    let style = Style {
        code: glyph.mono,
        ..glyph.face.style
    };
    if glyph.mono {
        return (style, as_code(&glyph.text).collect());
    }
    (style, glyph.text.to_string())
}

/// Whether `glyph` is a letter or digit, of any alphabet, outside the code
/// font.
fn is_prose(glyph: &Glyph) -> bool {
    !glyph.mono && glyph.text.chars().any(char::is_alphanumeric)
}

/// Whether `glyph` is a letter, of any alphabet, outside the code font.
fn is_prose_letter(glyph: &Glyph) -> bool {
    !glyph.mono && glyph.text.chars().any(char::is_alphabetic)
}

/// `glyphs` split into lines where the baseline moves.
pub fn lines_of(glyphs: Vec<Glyph>) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for glyph in glyphs {
        match lines.last_mut() {
            Some(line) if !is_new_line(line.glyphs.last(), &glyph) => line.glyphs.push(glyph),
            _ => lines.push(Line {
                glyphs: vec![glyph],
            }),
        }
    }
    lines
}

fn is_new_line(previous: Option<&Glyph>, glyph: &Glyph) -> bool {
    previous.is_none_or(|p| (glyph.y - p.y).abs() > p.size * LINE_SHIFT)
}

fn is_word_gap(previous: &Glyph, glyph: &Glyph) -> bool {
    let went_back = previous.x - glyph.end > previous.em;
    let went_on = glyph.x - previous.end > previous.em * WORD_GAP;
    (went_back || went_on) && !glyph.text.starts_with(' ')
}

#[cfg(test)]
mod tests {
    use crate::model::{Block, Inline};
    use crate::readers::pdf::test_pdf::{
        Text, Writer, pdf, pdf_with_info, pdf_with_latex_fonts, text,
    };
    use crate::readers::pdf::{read_pdf, read_pdf_book};

    fn blocks(page: Vec<Text>) -> Vec<Block> {
        read_pdf(&pdf(&[page]), None).unwrap().blocks
    }

    fn para(text: &str) -> Block {
        Block::Paragraph(vec![Inline::Text(text.to_string())])
    }

    #[test]
    fn read_pdf_drops_space_that_takes_no_room() {
        // The space starts where "firs" ends, and "t" starts over it.
        let page = vec![
            text("firs", 72.0, 700.0),
            text(" ", 87.996, 700.0),
            text("t", 87.996, 700.0),
        ];

        assert_eq!(blocks(page), [para("first")]);
    }

    #[test]
    fn read_pdf_keeps_space_of_a_font_without_widths() {
        // The end of "a" is a guess, 6 pt on, and "b" starts over the space.
        let page = vec![
            text("a", 72.0, 700.0),
            text(" ", 78.0, 700.0),
            text("b", 78.0, 700.0),
        ];

        let model = read_pdf(&pdf_with_latex_fonts(&[page]), None).unwrap();

        assert_eq!(model.blocks, [para("a b")]);
    }

    #[test]
    fn read_pdf_keeps_spaces_of_text_drawn_from_right_to_left() {
        // Each glyph is placed to the left of the one before.
        let page = vec![
            text("b", 90.0, 700.0),
            text(" ", 84.0, 700.0),
            text("a", 76.0, 700.0),
        ];

        assert_eq!(blocks(page), [para("b a")]);
    }

    #[test]
    fn read_pdf_separates_text_drawn_back_to_the_left() {
        // The page number is drawn first, on the right.
        let page = vec![text("3", 400.0, 700.0), text("Bad Code", 72.0, 700.0)];

        assert_eq!(blocks(page), [para("3 Bad Code")]);
    }

    #[test]
    fn read_pdf_does_not_double_a_space_drawn_after_going_back() {
        let page = vec![text("3", 400.0, 700.0), text(" Bad Code", 72.0, 700.0)];

        assert_eq!(blocks(page), [para("3 Bad Code")]);
    }

    #[test]
    fn book_leaves_out_a_running_head_whose_number_is_drawn_first() {
        // The head is on every other page, as on the odd pages of a book.
        let body = ["Alfa.", "", "Beta.", "", "Gama."];
        let page = |(index, body): (usize, &&str)| match *body {
            "" => vec![text("Delta.", 72.0, 500.0)],
            body => vec![
                text(&(index + 1).to_string(), 400.0, 750.0),
                text("Bad Code", 72.0, 750.0),
                text(body, 72.0, 500.0),
            ],
        };
        let pages: Vec<_> = body.iter().enumerate().map(page).collect();
        let bytes = pdf_with_info(&pages, "/Title (Bad Code)");

        let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();

        let mut found = book.model.blocks;
        found.retain(|block| *block != Block::PageBreak);
        let expected = ["Alfa.", "Delta.", "Beta.", "Delta.", "Gama."].map(para);
        assert_eq!(found, expected);
    }

    #[test]
    fn read_pdf_keeps_spaces_of_text_turned_sideways() {
        // Turned 90°, every glyph has the same x. Narrow letters climb too
        // little to break the line.
        let mut writer = Writer::default();
        let content = b"BT /F1 12 Tf 0 1 -1 0 300 400 Tm (i i) Tj ET".to_vec();
        writer.document(&[content], "", "<< >>");

        let model = read_pdf(&writer.finish(), None).unwrap();

        assert_eq!(model.blocks, [para("i i")]);
    }
}
