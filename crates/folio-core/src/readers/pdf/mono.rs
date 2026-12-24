//! Which fonts of a document are monospaced, decided by the widths of the
//! glyphs they draw, not by their names or flags (spec 07, "Código no PDF").

use super::glyphs::{Glyph, PageContent};

use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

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

/// The plain name of each font that tells it.
type Names = BTreeMap<u128, Rc<str>>;

impl MonoFonts {
    /// The monospaced fonts among those that drew `glyphs`, which are the
    /// glyphs of the whole document. Invisible text tells nothing.
    pub fn of<'g>(glyphs: impl Iterator<Item = &'g Glyph>) -> Self {
        let mut names = Names::new();
        let visible = glyphs
            .filter(|glyph| !glyph.invisible)
            .inspect(|glyph| names.extend(glyph.font.zip(glyph.face.name.clone())));
        let widths = widths_of(visible);
        let decided = decided_advances(&widths, &names);
        let mono = widths.iter().filter(|(font, widths)| {
            let namesakes = names.get(font).and_then(|name| decided.get(name));
            own_advance(widths).is_some()
                || namesakes.is_some_and(|advances| is_as_wide_as(widths, advances))
        });
        Self(mono.map(|(&font, _)| font).collect())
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

/// The advance that tells on its own that a font is monospaced.
fn own_advance(widths: &BTreeMap<char, f64>) -> Option<f64> {
    if !has_enough_letters(widths) {
        return None;
    }
    let near = |a: f64| widths.values().filter(|&&b| same_advance(a, b)).count();
    let common = widths.values().copied().max_by_key(|&a| near(a))?;
    let one_advance = near(common) * 100 >= widths.len() * SAME_ADVANCE_PERCENT
        && narrow_letters_have(widths, common);
    one_advance.then_some(common)
}

/// The advances of the fonts decided on their own, by name. Each one is
/// listed once, so that many fonts of a name cost no more than a few.
fn decided_advances(widths: &Widths, names: &Names) -> BTreeMap<Rc<str>, Vec<f64>> {
    let mut decided: BTreeMap<Rc<str>, Vec<f64>> = BTreeMap::new();
    let own = widths
        .iter()
        .filter_map(|(font, widths)| names.get(font).cloned().zip(own_advance(widths)));
    for (name, advance) in own {
        let advances = decided.entry(name).or_default();
        if !advances.iter().any(|&other| same_advance(other, advance)) {
            advances.push(advance);
        }
    }
    decided
}

/// Whether a font with too little to tell on its own, as a variant used for
/// a keyword or two, draws all it draws as wide as one of its name. It
/// must draw a letter: digits have a single width in almost every font.
fn is_as_wide_as(widths: &BTreeMap<char, f64>, advances: &[f64]) -> bool {
    if !widths.keys().any(char::is_ascii_alphabetic) {
        return false;
    }
    let is_every = |advance: f64| widths.values().all(|&w| same_advance(w, advance));
    advances.iter().any(|&advance| is_every(advance))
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
/// draws in the whole document. A document mostly in monospaced fonts is
/// typewritten, so none is marked: there they are the font of the prose.
pub fn mark_mono(pages: &mut [PageContent]) {
    let glyphs = || pages.iter().flat_map(|page| &page.glyphs);
    let fonts = MonoFonts::of(glyphs());
    if is_mostly_mono(glyphs(), &fonts) {
        return;
    }
    for glyph in pages.iter_mut().flat_map(|page| &mut page.glyphs) {
        glyph.mono = !glyph.invisible && fonts.contains(glyph);
    }
}

/// Whether more than half of the visible glyphs are in monospaced `fonts`.
fn is_mostly_mono<'g>(glyphs: impl Iterator<Item = &'g Glyph>, fonts: &MonoFonts) -> bool {
    let visible = glyphs.filter(|glyph| !glyph.invisible && !glyph.text.trim().is_empty());
    let (mut mono, mut all) = (0_usize, 0_usize);
    for glyph in visible {
        mono += usize::from(fonts.contains(glyph));
        all += 1;
    }
    mono * 2 > all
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
            invisible: false,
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

    /// A font named `name`, without a family, that draws `text`, every
    /// character `advance` wide.
    fn named_font(font: u128, name: &str, text: &str, advance: f64) -> Vec<Glyph> {
        let mut drawn = glyphs(text, advance);
        for glyph in &mut drawn {
            glyph.font = Some(font);
            glyph.face.name = Some(name.into());
        }
        drawn
    }

    /// A font of `family`, named after it, that draws `text`.
    fn font_of(font: u128, family: &str, text: &str, advance: f64) -> Vec<Glyph> {
        let mut drawn = named_font(font, family, text, advance);
        for glyph in &mut drawn {
            glyph.face.family = Some(family.into());
        }
        drawn
    }

    /// Whether a font of `family` that only draws `text` is monospaced
    /// beside a Courier code font as wide as it.
    fn beside_code_font(family: &str, text: &str, advance: f64) -> bool {
        let mut drawn = font_of(1, "Courier", "let x = run();", advance);
        let other = font_of(2, family, text, advance);
        drawn.extend(other.clone());
        MonoFonts::of(drawn.iter()).contains(&other[0])
    }

    #[test]
    fn rarely_used_font_as_wide_as_the_code_font_is_monospaced() {
        // A bold variant that only draws one keyword.
        assert!(beside_code_font("Courier", "and", 600.0));
    }

    #[test]
    fn rarely_used_font_of_another_family_is_not_monospaced() {
        // Times-Italic draws `2`, `7` and `n` as wide as Inconsolata does.
        assert!(!beside_code_font("Times", "27n", 500.0));
    }

    #[test]
    fn font_of_digits_as_wide_as_the_code_font_is_not_monospaced() {
        // The digits of a proportional font may be as wide as code.
        assert!(!beside_code_font("Times", "2024", 500.0));
    }

    #[test]
    fn rarely_used_variant_of_a_font_without_family_is_monospaced() {
        // LaTeX's `LMMono10`: the italic only draws one keyword.
        let mut drawn = named_font(1, "LMMono10", "let x = run();", 525.0);
        let italic = named_font(2, "LMMono10", "for", 525.0);
        drawn.extend(italic.clone());
        assert!(MonoFonts::of(drawn.iter()).contains(&italic[0]));
    }

    #[test]
    fn font_of_another_name_in_the_same_family_is_not_monospaced() {
        // `FontFamily (Computer Modern)` joins the code and the prose fonts.
        let mut drawn = named_font(1, "CMTT8", "let x = run();", 500.0);
        let prose = named_font(2, "CMR8", "2024", 500.0);
        let digit = drawn.len();
        drawn.extend(prose);
        for glyph in &mut drawn {
            glyph.face.family = Some("Computer Modern".into());
        }
        assert!(!MonoFonts::of(drawn.iter()).contains(&drawn[digit]));
    }

    #[test]
    fn font_of_digits_with_the_name_of_the_code_font_is_not_monospaced() {
        // `MS-Gothic` and `MS-PMincho` are both `MS` once the style is cut.
        let mut drawn = named_font(1, "MS", "let x = run();", 500.0);
        let prose = named_font(2, "MS", "2024", 500.0);
        let digit = drawn.len();
        drawn.extend(prose);
        assert!(!MonoFonts::of(drawn.iter()).contains(&drawn[digit]));
    }

    #[test]
    fn invisible_glyphs_are_no_evidence_of_a_monospaced_font() {
        let mut drawn = glyphs("let x = run();", 600.0);
        drawn.iter_mut().for_each(|glyph| glyph.invisible = true);
        assert!(!is_mono(&drawn));
    }

    #[test]
    fn invisible_glyphs_do_not_make_a_document_mostly_monospaced() {
        let mut drawn = glyphs("let x = run();", 600.0);
        // A layer in the code font, longer than the prose.
        let mut layer = glyphs(&"let x = run();".repeat(4), 600.0);
        layer.iter_mut().for_each(|glyph| glyph.invisible = true);
        let mut prose = glyphs("A rotina soma as parcelas.", 500.0);
        prose.iter_mut().for_each(|glyph| glyph.font = Some(2));
        prose.iter_mut().for_each(|glyph| glyph.advance = None);
        drawn.extend(layer.into_iter().chain(prose));
        let mut pages = [PageContent {
            glyphs: drawn,
            ..PageContent::default()
        }];
        mark_mono(&mut pages);
        assert!(pages[0].glyphs[0].mono);
    }
}
