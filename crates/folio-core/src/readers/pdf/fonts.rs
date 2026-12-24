//! The style of each glyph, from the dictionary of its font: hayro gives
//! a glyph the identity of its font program, which is matched against the
//! fonts of the page resources (spec 07, spike S1).

use super::family::{family_of, plain_name};
use super::text_string;
use hayro_font::{CharCode, Font, FontCache, FontGlyph, OutlineGlyph};
use hayro_interpret::InterpreterSettings;
use std::rc::Rc;

use hayro_interpret::hayro_syntax::object::{Dict, Name, Stream, String as PdfString};
use hayro_interpret::hayro_syntax::page::Resources;

/// A font weight from this one up is bold.
const BOLD_WEIGHT: f32 = 600.0;
/// Without a weight, a vertical stem this wide or wider may be bold: 114 in
/// pdflatex's CMBX10 against 69 in CMR10, 139 in Times-Bold against 85.
const BOLD_STEM: f32 = 110.0;
/// Font descriptor flags (PDF 32000, 9.8.2).
const ITALIC_FLAG: u32 = 1 << 6;
const FORCE_BOLD_FLAG: u32 = 1 << 18;
const BOLD_NAMES: [&str; 5] = ["bold", "black", "heavy", "semibold", "demi"];
const ITALIC_NAMES: [&str; 2] = ["italic", "oblique"];

/// The emphasis of a glyph, and whether it is code.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    /// Never set by the font: monospaced fonts are told by their widths.
    pub code: bool,
}

/// The family and emphasis of the font that drew a glyph; the family is
/// shared by every glyph of the font.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FontFace {
    pub family: Option<Rc<str>>,
    /// The `BaseFont` name without subset tag, style and suffix.
    pub name: Option<Rc<str>>,
    pub style: Style,
}

/// Form XObjects nested deeper than this are not searched for fonts,
/// which also stops a form that draws itself.
const MAX_FORM_DEPTH: usize = 8;

/// The fonts a page declares, in its resources or in those of the forms
/// it draws, each with its style.
pub struct Fonts<'a> {
    known: Vec<(Font<'a>, FontFace)>,
}

impl<'a> Fonts<'a> {
    /// The fonts of `resources`, loaded through `cache`.
    pub fn of(
        resources: &Resources<'a>,
        cache: &FontCache<'a>,
        settings: &InterpreterSettings,
    ) -> Self {
        let mut fonts = Self { known: Vec::new() };
        fonts.add(resources, &Loader { cache, settings }, 0);
        fonts
    }

    /// Adds the fonts of `resources` and of the forms in them.
    fn add(&mut self, resources: &Resources<'a>, loader: &Loader<'_, 'a>, depth: usize) {
        for name in resources.fonts.keys() {
            let dict = resources.fonts.get::<Dict<'a>>(&*name);
            if let Some(known) = dict.and_then(|dict| loader.load(&dict)) {
                self.known.push(known);
            }
        }
        if depth < MAX_FORM_DEPTH {
            for forms in form_resources(resources) {
                self.add(&forms, loader, depth + 1);
            }
        }
    }

    /// The face of the font that drew `glyph`; plain and without a family
    /// when no declared font has its program.
    pub fn face(&self, glyph: &OutlineGlyph) -> FontFace {
        // Only the program and the glyph id are compared, so the length of
        // the code does not matter.
        let code = CharCode {
            value: glyph.char_code(),
            len: 1,
        };
        let same_program = |font: &Font<'a>| match font.glyph(glyph.glyph_id(), code) {
            FontGlyph::Outline(candidate) => candidate.identifier() == glyph.identifier(),
            FontGlyph::Type3(_) => false,
        };
        self.known
            .iter()
            .find(|(font, _)| same_program(font))
            .map(|(_, face)| face.clone())
            .unwrap_or_default()
    }
}

/// Loads fonts from their dictionaries.
struct Loader<'l, 'a> {
    cache: &'l FontCache<'a>,
    settings: &'l InterpreterSettings,
}

impl<'a> Loader<'_, 'a> {
    fn load(&self, dict: &Dict<'a>) -> Option<(Font<'a>, FontFace)> {
        let resolvers = (&self.settings.font_resolver, &self.settings.cmap_resolver);
        let font = self.cache.font(dict, resolvers.0, resolvers.1)?;
        let face = FontFace {
            family: family_of_font(dict).map(Rc::from),
            name: name_of_font(dict).map(Rc::from),
            style: style_of(dict),
        };
        Some((font, face))
    }
}

/// The resources of the form XObjects in `resources`.
fn form_resources<'a>(resources: &Resources<'a>) -> Vec<Resources<'a>> {
    let x_objects = &resources.x_objects;
    x_objects
        .keys()
        .filter_map(|name| x_objects.get::<Stream<'a>>(&*name))
        .filter(|stream| {
            stream
                .dict()
                .get::<Name<'_>>(b"Subtype")
                .is_some_and(|s| s.as_str() == "Form")
        })
        .filter_map(|stream| stream.dict().get::<Dict<'a>>(b"Resources"))
        .map(Resources::new)
        .collect()
}

/// The plain name of a font, from its `BaseFont` alone: a `FontFamily`
/// may be empty or shared by code and prose fonts.
fn name_of_font(font: &Dict<'_>) -> Option<String> {
    known_name(&font.get::<Name<'_>>(b"BaseFont")?)
}

/// A name that isn't UTF-8 (GBK, Shift-JIS) is unknown: `as_str` would
/// give all of them the same placeholder.
fn known_name(base_font: &Name<'_>) -> Option<String> {
    let name = plain_name(std::str::from_utf8(base_font).ok()?);
    (!name.is_empty()).then(|| name.to_owned())
}

/// The family of a font: the descriptor's `FontFamily`, or the one its
/// `BaseFont` names.
fn family_of_font(font: &Dict<'_>) -> Option<String> {
    let descriptor = font.get::<Dict<'_>>(b"FontDescriptor").unwrap_or_default();
    if let Some(family) = descriptor.get::<PdfString<'_>>(b"FontFamily") {
        return Some(text_string::decode(family.as_bytes()));
    }
    family_of(font.get::<Name<'_>>(b"BaseFont")?.as_str())
}

/// Whether the name leaves the weight to the stem width. A name made of
/// words, as `MinionPro`, says it by itself; one like `CMBX10` does not,
/// unless it states a plain style (`LMRoman10-Regular`). Nor does
/// "Medium", which may be the bold of its family (`Kp-Medium`).
fn stem_decides(base_font: &str) -> bool {
    let name = base_font.to_lowercase();
    let states_plain_style =
        name.contains("regular") || ITALIC_NAMES.iter().any(|word| name.contains(word));
    name.contains("medi") || (!states_plain_style && family_of(base_font).is_none())
}

/// What a font dictionary says about its weight and slant: the font
/// descriptor's weight, flags and angle, then the font name, then the
/// stem width, only for a name that doesn't say the weight.
fn style_of(font: &Dict<'_>) -> Style {
    let base_font = font.get::<Name<'_>>(b"BaseFont");
    let base_font = base_font.as_ref().map_or("", |name| name.as_str());
    let name = base_font.to_lowercase();
    let named = |words: &[&str]| words.iter().any(|word| name.contains(word));
    let descriptor = Descriptor::of(font);
    Style {
        bold: descriptor.weight.map_or_else(
            || named(&BOLD_NAMES) || (descriptor.has_wide_stem() && stem_decides(base_font)),
            |w| w >= BOLD_WEIGHT,
        ) || descriptor.flags & FORCE_BOLD_FLAG != 0,
        italic: descriptor.flags & ITALIC_FLAG != 0
            || descriptor.angle.is_some_and(|a| a != 0.0)
            || named(&ITALIC_NAMES),
        code: false,
    }
}

/// The entries of a font descriptor that tell the style.
struct Descriptor {
    flags: u32,
    weight: Option<f32>,
    angle: Option<f32>,
    stem: Option<f32>,
}

impl Descriptor {
    fn has_wide_stem(&self) -> bool {
        self.stem.is_some_and(|stem| stem >= BOLD_STEM)
    }

    fn of(font: &Dict<'_>) -> Self {
        let descriptor = font.get::<Dict<'_>>(b"FontDescriptor").unwrap_or_default();
        Self {
            flags: descriptor.get::<u32>(b"Flags").unwrap_or(0),
            weight: descriptor.get::<f32>(b"FontWeight"),
            angle: descriptor.get::<f32>(b"ItalicAngle"),
            stem: descriptor.get::<f32>(b"StemV"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::read_pdf;
    use super::super::test_pdf::{Writer, content, text};
    use super::*;
    use crate::model::{Block, Inline};

    /// A PDF that shows "Texto" in an embedded font called `base_font`,
    /// with no weight and `stem` as its `StemV`. A form declares it, so
    /// that the standard fonts of the page stay out of the way.
    fn pdf_with_named_font(base_font: &str, stem: u32) -> Vec<u8> {
        let mut writer = Writer::default();
        let file = writer.stream("/Subtype /Type1C", typst_assets::pdf::SERIF);
        let descriptor = writer.add(format!(
            "<< /Type /FontDescriptor /FontName /{base_font} /Flags 34 /ItalicAngle 0 /StemV {stem} /FontFile3 {file} 0 R >>"
        ));
        let font = writer.add(format!(
            "<< /Type /Font /Subtype /Type1 /BaseFont /{base_font} /Encoding /WinAnsiEncoding /FontDescriptor {descriptor} 0 R >>"
        ));
        let form = writer.stream(
            &format!("/Type /XObject /Subtype /Form /BBox [0 0 612 792] /Resources << /Font << /F1 {font} 0 R >> >>"),
            &content(&[text("Texto", 72.0, 700.0)]),
        );
        let resources = format!("/XObject << /X1 {form} 0 R >>");
        writer.document(&[b"/X1 Do".to_vec()], &resources, "<< >>");
        writer.finish()
    }

    #[test]
    fn read_pdf_does_not_take_wide_stem_of_a_named_font_as_bold() {
        let pdf = pdf_with_named_font("MinionPro-Regular", 143);

        let model = read_pdf(&pdf, None).unwrap();

        assert_eq!(
            model.blocks,
            [Block::Paragraph(vec![Inline::Text("Texto".to_string())])]
        );
    }

    #[test]
    fn read_pdf_reads_bold_of_a_medium_font_from_stem_width() {
        let pdf = pdf_with_named_font("Kp-Medium", 122);

        let model = read_pdf(&pdf, None).unwrap();

        let bold = Inline::Bold(vec![Inline::Text("Texto".to_string())]);
        assert_eq!(model.blocks, [Block::Paragraph(vec![bold])]);
    }

    #[test]
    fn font_name_that_is_not_utf8_is_unknown() {
        // A GBK name, as Chinese PDFs write it.
        let base_font = Name::new(b"\xcb\xce\xcc\xe5").unwrap();
        assert_eq!(known_name(&base_font), None);
    }

    #[test]
    fn read_pdf_does_not_take_wide_stem_of_a_font_named_regular_as_bold() {
        let pdf = pdf_with_named_font("LMRoman10-Regular", 151);

        let model = read_pdf(&pdf, None).unwrap();

        assert_eq!(
            model.blocks,
            [Block::Paragraph(vec![Inline::Text("Texto".to_string())])]
        );
    }

    #[test]
    fn read_pdf_does_not_take_wide_stem_of_a_font_named_italic_as_bold() {
        let pdf = pdf_with_named_font("LMRoman10-Italic", 150);

        let model = read_pdf(&pdf, None).unwrap();

        let italic = Inline::Italic(vec![Inline::Text("Texto".to_string())]);
        assert_eq!(model.blocks, [Block::Paragraph(vec![italic])]);
    }

    #[test]
    fn read_pdf_reads_bold_of_an_unnamed_font_from_stem_width() {
        let pdf = pdf_with_named_font("SFBX1200", 151);

        let model = read_pdf(&pdf, None).unwrap();

        let bold = Inline::Bold(vec![Inline::Text("Texto".to_string())]);
        assert_eq!(model.blocks, [Block::Paragraph(vec![bold])]);
    }
}
