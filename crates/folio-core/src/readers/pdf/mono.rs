//! Which fonts of a document are monospaced, decided by the widths of the
//! glyphs they draw, not by their names or flags (spec 07, "Código no PDF").

use super::glyphs::{Glyph, PageContent};

use std::collections::{BTreeMap, HashSet};

/// A glyph this far from the common advance, in thousandths of the font
/// size, still has the same width: font programs round their widths.
const SAME_ADVANCE: f64 = 1.0;

/// Fewer different letters than this prove nothing: the digits and signs
/// of a proportional font often share one width.
const LETTERS_TO_TELL: usize = 5;

/// The share of the characters of a monospaced font that must have the
/// common advance: some draw a few glyphs, such as ligatures, wider.
const SAME_ADVANCE_PERCENT: usize = 90;

/// Letters a proportional font draws narrower. In Helvetica the digits and
/// many letters share one width, so only these tell it apart.
const NARROW_LETTERS: [char; 6] = ['f', 'i', 'j', 'l', 'r', 't'];

/// The monospaced fonts of a document.
pub struct MonoFonts(HashSet<u128>);

/// The advance of each different character each font draws.
type Widths = BTreeMap<u128, BTreeMap<char, f64>>;

impl MonoFonts {
    /// The monospaced fonts among those that drew `glyphs`, which are the
    /// glyphs of the whole document.
    pub fn of<'g>(glyphs: impl Iterator<Item = &'g Glyph>) -> Self {
        let mono = widths_of(glyphs)
            .into_iter()
            .filter(|(_, widths)| has_enough_letters(widths) && has_one_advance(widths));
        Self(mono.map(|(font, _)| font).collect())
    }

    /// Whether the font of `glyph` is monospaced.
    pub fn contains(&self, glyph: &Glyph) -> bool {
        glyph.font.is_some_and(|font| self.0.contains(&font))
    }
}

/// The widths each font draws, leaving out the fonts that draw a character
/// in two widths: PDF fonts may share a program, and in doubt it is prose.
fn widths_of<'g>(glyphs: impl Iterator<Item = &'g Glyph>) -> Widths {
    let mut widths = Widths::new();
    let mut two_widths = HashSet::new();
    let visible =
        glyphs.filter_map(|g| Some((g.font?, visible_ascii(&g.text)?, declared(g.advance)?)));
    for (font, character, advance) in visible {
        let drawn = widths.entry(font).or_default();
        if !same_advance(*drawn.entry(character).or_insert(advance), advance) {
            two_widths.insert(font);
        }
    }
    widths.retain(|font, _| !two_widths.contains(font));
    widths
}

/// The advance of a glyph when its font declares it: without widths, a
/// simple font reports 0 (`MissingWidth`) and a Type0 font 1000 (`DW`).
pub(super) fn declared(advance: Option<f64>) -> Option<f64> {
    advance.filter(|&width| width > 0.0 && width < 1000.0)
}

/// The character of a glyph that draws one visible ASCII character.
fn visible_ascii(text: &str) -> Option<char> {
    let mut characters = text.chars();
    let first = characters.next().filter(char::is_ascii_graphic)?;
    characters.next().is_none().then_some(first)
}

fn has_enough_letters(widths: &BTreeMap<char, f64>) -> bool {
    let letters = widths.keys().filter(|c| c.is_ascii_alphabetic());
    letters.count() >= LETTERS_TO_TELL
}

fn has_one_advance(widths: &BTreeMap<char, f64>) -> bool {
    let near = |a: f64| widths.values().filter(|&&b| same_advance(a, b)).count();
    let common = widths.values().copied().max_by_key(|&a| near(a));
    common.is_some_and(|common| {
        near(common) * 100 >= widths.len() * SAME_ADVANCE_PERCENT
            && narrow_letters_have(widths, common)
    })
}

fn same_advance(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME_ADVANCE
}

/// Whether every narrow letter drawn moves the pen by `advance`.
fn narrow_letters_have(widths: &BTreeMap<char, f64>, advance: f64) -> bool {
    let mut narrow = NARROW_LETTERS
        .iter()
        .filter_map(|c| widths.get(c))
        .peekable();
    narrow.peek().is_some() && narrow.all(|&width| same_advance(width, advance))
}

/// Marks the glyphs of monospaced fonts, told apart by what each font
/// draws in the whole document.
pub fn mark_mono(pages: &mut [PageContent]) {
    let fonts = MonoFonts::of(pages.iter().flat_map(|page| &page.glyphs));
    for glyph in pages.iter_mut().flat_map(|page| &mut page.glyphs) {
        glyph.mono = fonts.contains(glyph);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readers::pdf::fonts::FontFace;

    /// A glyph of the font `1` that moves the pen by `advance`.
    fn glyph(character: char, advance: f64) -> Glyph {
        Glyph {
            text: character.to_string(),
            x: 0.0,
            y: 0.0,
            end: 0.0,
            size: 10.0,
            em: 10.0,
            face: FontFace::default(),
            font: Some(1),
            advance: Some(advance),
            mono: false,
        }
    }

    fn glyphs(characters: &str, advance: f64) -> Vec<Glyph> {
        characters.chars().map(|c| glyph(c, advance)).collect()
    }

    fn is_mono(drawn: &[Glyph]) -> bool {
        MonoFonts::of(drawn.iter()).contains(&drawn[0])
    }

    #[test]
    fn finds_monospaced_font_by_equal_advances() {
        assert!(is_mono(&glyphs("let x = run();", 600.0)));
    }

    #[test]
    fn font_with_few_letters_is_not_monospaced() {
        // Digits of a proportional font share one width.
        assert!(!is_mono(&glyphs("0123456789 abcd.", 556.0)));
    }

    #[test]
    fn tolerates_few_glyphs_of_other_width() {
        // Two of twenty characters, the first ones in order, are narrower.
        let mut drawn = glyphs("abcdefghijklmnopqr", 600.0);
        drawn.extend(glyphs("!.", 300.0));
        assert!(is_mono(&drawn));
    }

    #[test]
    fn font_without_known_widths_is_not_monospaced() {
        let mut drawn = glyphs("abcdefgh", 500.0);
        drawn.iter_mut().for_each(|glyph| glyph.advance = None);
        assert!(!is_mono(&drawn));
    }

    #[test]
    fn font_with_undeclared_widths_is_not_monospaced() {
        // What a font without widths reports: `MissingWidth` or `DW`.
        let undeclared = [0.0, 1000.0].map(|width| is_mono(&glyphs("let x = run();", width)));
        assert_eq!(undeclared, [false, false]);
    }

    #[test]
    fn font_with_narrower_i_is_not_monospaced() {
        // A footer in Helvetica: only the `i` is not 556 wide.
        let mut drawn = glyphs("pagna10de30", 556.0);
        drawn.push(glyph('i', 222.0));
        assert!(!is_mono(&drawn));
    }

    #[test]
    fn font_without_narrow_letters_is_not_monospaced() {
        assert!(!is_mono(&glyphs("abcdeghnopqu", 556.0)));
    }

    #[test]
    fn font_that_draws_a_character_in_two_widths_is_not_monospaced() {
        // Two fonts of a PDF may share the program that replaces them.
        let mut drawn = vec![glyph('x', 500.0)];
        drawn.extend(glyphs("let x = run();", 600.0));
        assert!(!is_mono(&drawn));
    }
}
