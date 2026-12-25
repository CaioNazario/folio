//! The glyphs of each page, as hayro draws them, in content order.

mod visible;

use std::mem;
use std::ops::Range;

use hayro_interpret::font::{Glyph as Drawn, GlyphRun, PositionedGlyph};
use hayro_interpret::hayro_cmap::BfString;
use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::hayro_syntax::page::Page;

use super::figures::{Stroke, Strokes};
use super::fonts::{FontFace, Fonts};
use super::images::{self, PageImage};
use super::lines::{Line, lines_of};
use super::tables::PageTable;
use hayro_font::FontCache;
use hayro_interpret::kurbo::{Affine, BezPath, Point, Rect, Shape};
use hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, RasterImage, SoftMask, TransformExt, interpret_page,
};

/// A glyph with the text it stands for, placed on the page: `x` and `y`
/// are its origin on the baseline, from the top left; `end` is where the
/// next glyph would start; `size` is the font size; `face` comes from the
/// font dictionary.
#[derive(Debug, Clone, PartialEq)]
pub struct Glyph {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub end: f64,
    pub size: f64,
    /// The measure of horizontal gaps: the mean of the horizontal and
    /// vertical scales. The horizontal one alone would not do, because
    /// hayro stretches each letter of a font it substitutes.
    pub em: f64,
    pub face: FontFace,
    /// The identity of the font program; `None` for a Type3 font.
    pub font: Option<u128>,
    /// How far the glyph moves the pen, in thousandths of the font size;
    /// `None` when the font does not say.
    pub advance: Option<f64>,
    /// Whether the font is monospaced, known once the whole document is read.
    pub mono: bool,
    /// Whether the page draws it invisible (`3 Tr`), as the text layer of a
    /// scanned page is.
    pub invisible: bool,
}

/// What one page draws: its glyphs and its images, in content order.
#[derive(Debug, Default)]
pub struct PageContent {
    pub glyphs: Vec<Glyph>,
    pub images: Vec<PageImage>,
    /// What the page draws with paths, kept only for a book.
    pub strokes: Vec<Stroke>,
    /// The tables taken out of the glyphs, in order, only for a book.
    pub tables: Vec<PageTable>,
    /// The visible part of the page.
    pub area: Rect,
}

impl PageContent {
    /// Takes out the glyphs of every line that `goes` picks, the lines
    /// being those of [`lines_of`]. Each image stays between the glyphs it
    /// was drawn between.
    pub fn remove_lines(&mut self, mut goes: impl FnMut(&Line) -> bool) {
        self.cut_lines(|line| {
            let all = 0..line.glyph_count();
            goes(line).then_some(all).into_iter().collect()
        });
    }

    /// [`Self::remove_lines`] for parts of lines: `cut` picks the runs of
    /// glyphs of each line to take out, in order and apart from each other.
    /// Returns the glyphs taken out, in order.
    pub fn cut_lines(&mut self, mut cut: impl FnMut(&Line) -> Vec<Range<usize>>) -> Vec<Glyph> {
        let (mut drawn, mut gone, mut taken) = (0, Vec::new(), Vec::new());
        let count = self.glyphs.len();
        let lines = lines_of(mem::take(&mut self.glyphs));
        self.glyphs.reserve_exact(count);
        for line in lines {
            let start = drawn;
            drawn += line.glyph_count();
            let cuts = cut(&line);
            split_off(line.into_glyphs(), &cuts, &mut self.glyphs, &mut taken);
            gone.extend(cuts.iter().map(|c| start + c.start..start + c.end));
        }
        self.count_images_without(&gone);
        taken
    }

    /// Takes off the count of each image the `gone` glyphs drawn before it.
    fn count_images_without(&mut self, gone: &[Range<usize>]) {
        for image in &mut self.images {
            let before =
                |range: &Range<usize>| range.end.min(image.after).saturating_sub(range.start);
            image.after -= gone.iter().map(before).sum::<usize>();
        }
    }
}

/// Sends the `glyphs` at the indexes of `cuts` to `taken`, the others to
/// `kept`.
fn split_off(
    glyphs: Vec<Glyph>,
    cuts: &[Range<usize>],
    kept: &mut Vec<Glyph>,
    taken: &mut Vec<Glyph>,
) {
    for (index, glyph) in glyphs.into_iter().enumerate() {
        let cut = cuts.iter().any(|cut| cut.contains(&index));
        if cut { &mut *taken } else { &mut *kept }.push(glyph);
    }
}

/// The content of every page of `pdf`. After each page, `on_page(read,
/// total)` says whether to go on; `None` when it stopped.
pub fn pages(pdf: &Pdf, on_page: &mut dyn FnMut(usize, usize) -> bool) -> Option<Vec<PageContent>> {
    every_page(pdf, false, on_page)
}

/// [`pages`], keeping also what each page draws with paths.
pub fn pages_with_strokes(
    pdf: &Pdf,
    on_page: &mut dyn FnMut(usize, usize) -> bool,
) -> Option<Vec<PageContent>> {
    every_page(pdf, true, on_page)
}

fn every_page(
    pdf: &Pdf,
    strokes: bool,
    on_page: &mut dyn FnMut(usize, usize) -> bool,
) -> Option<Vec<PageContent>> {
    let cache = InterpreterCache::new();
    let fonts = FontCache::new();
    let settings = InterpreterSettings::default();
    let all = pdf.pages();
    let mut pages = Vec::new();
    for page in all.iter() {
        pages.push(content_of(page, &cache, &fonts, &settings, strokes));
        if !on_page(pages.len(), all.len()) {
            return None;
        }
    }
    Some(pages)
}

/// The glyphs and images hayro draws on one page.
fn content_of<'a>(
    page: &Page<'a>,
    cache: &InterpreterCache<'a>,
    fonts: &FontCache<'a>,
    settings: &InterpreterSettings,
    strokes: bool,
) -> PageContent {
    let (width, height) = page.render_dimensions();
    let area = Rect::new(0.0, 0.0, f64::from(width), f64::from(height));
    let transform = page.initial_transform(true).to_kurbo();
    let mut context = Context::new(transform, area, cache, page.xref(), settings.clone());
    let mut collector = Collector {
        glyphs: Vec::new(),
        images: Vec::new(),
        fonts: Fonts::of(page.resources(), fonts, settings),
        area,
        strokes: strokes.then(|| Strokes::new(area)),
    };
    interpret_page(page, &mut context, &mut collector);
    let mut content = collector.into_content();
    content.remove_lines(|line| !visible::shows_line(area, line));
    content
}

/// A device that keeps the glyphs, the raster images and, for a book, the
/// paths.
struct Collector<'a> {
    glyphs: Vec<Glyph>,
    images: Vec<PageImage>,
    fonts: Fonts<'a>,
    /// The visible part of the page.
    area: Rect,
    /// `None` when the paths are not asked for.
    strokes: Option<Strokes>,
}

impl Collector<'_> {
    fn into_content(self) -> PageContent {
        PageContent {
            glyphs: self.glyphs,
            images: self.images,
            strokes: self.strokes.map(Strokes::found).unwrap_or_default(),
            area: self.area,
            ..PageContent::default()
        }
    }
}

impl<'a> Device<'a> for Collector<'a> {
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, mode: &DrawMode) {
        let placed: Vec<Glyph> = run
            .glyphs()
            .iter()
            .filter_map(|glyph| placed(glyph, props.transform, &self.fonts))
            .map(|glyph| Glyph {
                invisible: matches!(mode, DrawMode::Invisible),
                ..glyph
            })
            .collect();
        // Text filled and stroked (`2 Tr`, simulated bold) is drawn twice.
        if matches!(mode, DrawMode::Stroke(_)) && self.glyphs.ends_with(&placed) {
            return;
        }
        self.glyphs.extend(placed);
    }

    fn draw_path(&mut self, path: &BezPath, props: DrawProps<'a>, _: &DrawMode) {
        if let Some(strokes) = &mut self.strokes {
            strokes.add(path, &props);
        }
    }
    fn push_clip_path(&mut self, clip: &ClipPath) {
        if let Some(strokes) = &mut self.strokes {
            strokes.clip(clip.path.bounding_box());
        }
    }
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        let Image::Raster(raster) = image else { return };
        let bounds = bounds_of(&raster, props.transform);
        if !visible::shows(self.area, bounds) {
            return;
        }
        let encoded = images::encode(&raster);
        let found = encoded.map(|(bytes, mime)| PageImage {
            after: self.glyphs.len(),
            width: bounds.width(),
            height: bounds.height(),
            bytes,
            mime,
            area: bounds,
            alt: String::new(),
        });
        self.images
            .extend(found.filter(|image| !image.is_ornament()));
    }
    fn pop_clip(&mut self) {
        if let Some(strokes) = &mut self.strokes {
            strokes.unclip();
        }
    }
    fn pop_transparency_group(&mut self) {}
}

/// Where `raster` lands on the page: `transform` maps its pixel grid there.
fn bounds_of(raster: &RasterImage<'_>, transform: Affine) -> Rect {
    let (width, height) = (raster.width(), raster.height());
    let pixels = Rect::new(0.0, 0.0, f64::from(width), f64::from(height));
    transform.transform_rect_bbox(pixels)
}

/// `glyph` on the page through `transform`, or `None` when it has no text.
fn placed(glyph: &PositionedGlyph<'_>, transform: Affine, fonts: &Fonts<'_>) -> Option<Glyph> {
    let text = text_of(glyph.as_unicode()?);
    // Glyph space has 1000 units per em.
    let to_page = transform * glyph.transform();
    let origin = to_page * Point::ORIGIN;
    let advance = advance(glyph);
    // A glyph of unknown width still needs an end to tell words apart.
    let pen = Point::new(advance.unwrap_or(500.0), 0.0);
    let (face, font) = font_of(glyph, fonts);
    Some(Glyph {
        text,
        x: origin.x,
        y: origin.y,
        end: (to_page * pen).x,
        size: height_of(to_page),
        em: to_page.determinant().abs().sqrt() * 1000.0,
        face,
        font,
        advance,
        mono: false,
        invisible: false,
    })
}

/// The font size on the page: the height of the em above the baseline,
/// whatever the horizontal scaling or the slant.
fn height_of(to_page: Affine) -> f64 {
    let [a, b, c, d, _, _] = to_page.as_coeffs();
    let baseline = a.hypot(b);
    if baseline == 0.0 {
        return 0.0;
    }
    let height = (a * d - b * c).abs() / baseline * 1000.0;
    // To thousandths of a point: the division can land one float step
    // below the size and tip it over a rounding edge of the size keys.
    (height * 1000.0).round() / 1000.0
}

/// The face of the font of `glyph` and the identity of its program.
fn font_of(glyph: &Drawn<'_>, fonts: &Fonts<'_>) -> (FontFace, Option<u128>) {
    match glyph {
        Drawn::Outline(outline) => (fonts.face(outline), Some(outline.identifier().font_key())),
        Drawn::Type3(_) => (FontFace::default(), None),
    }
}

/// How far `glyph` moves the pen, in glyph space.
fn advance(glyph: &Drawn<'_>) -> Option<f64> {
    let width = match glyph {
        Drawn::Outline(outline) => outline.advance_width(),
        Drawn::Type3(type3) => type3.advance_width().map(|w| w * 1000.0),
    };
    width.map(f64::from)
}

fn text_of(unicode: BfString) -> String {
    match unicode {
        BfString::Char(c) => c.to_string(),
        BfString::String(s) => s,
    }
}

#[cfg(test)]
mod tests {
    use super::height_of;
    use crate::model::{Block, Inline};
    use crate::readers::pdf::headings::key;
    use crate::readers::pdf::read_pdf;
    use crate::readers::pdf::test_pdf::{Text, pdf, text};
    use hayro_interpret::kurbo::Affine;

    fn blocks(page: Vec<Text>) -> Vec<Block> {
        read_pdf(&pdf(&[page]), None).unwrap().blocks
    }

    fn para(text: &str) -> Block {
        Block::Paragraph(vec![Inline::Text(text.to_string())])
    }

    #[test]
    fn read_pdf_reads_filled_and_stroked_text_once() {
        let page = vec![text("Title", 72.0, 700.0).rendered(2)];

        assert_eq!(blocks(page), [para("Title")]);
    }

    #[test]
    fn read_pdf_keeps_text_that_is_only_stroked() {
        let page = vec![text("Title", 72.0, 700.0).rendered(1)];

        assert_eq!(blocks(page), [para("Title")]);
    }

    #[test]
    fn read_pdf_keeps_paragraph_of_horizontally_scaled_text_together() {
        let page = vec![
            text("Aos dez dias", 72.0, 700.0).scaled(157.0),
            text("do mês de março.", 72.0, 686.0).scaled(81.0),
        ];

        assert_eq!(blocks(page), [para("Aos dez dias do mês de março.")]);
    }

    #[test]
    fn read_pdf_sizes_slanted_text_as_upright() {
        let page = vec![
            text("Aos dez dias", 72.0, 700.0),
            text("do mês de março.", 72.0, 686.0).slanted(0.333),
        ];

        assert_eq!(blocks(page), [para("Aos dez dias do mês de março.")]);
    }

    #[test]
    fn read_pdf_keeps_words_of_condensed_text_apart() {
        // Each word placed 1.5 pt after the end of the one before.
        let page = vec![
            text("Aos", 72.0, 700.0).scaled(50.0),
            text("dez", 83.838, 700.0).scaled(50.0),
            text("dias", 95.01, 700.0).scaled(50.0),
        ];

        assert_eq!(blocks(page), [para("Aos dez dias")]);
    }

    #[test]
    fn read_pdf_keeps_letters_of_expanded_text_together() {
        // Each letter placed 1.88 pt after the end of the one before.
        let page = vec![
            text("A", 72.0, 700.0).scaled(157.0),
            text("t", 86.446, 700.0).scaled(157.0),
            text("a", 93.564, 700.0).scaled(157.0),
        ];

        assert_eq!(blocks(page), [para("Ata")]);
    }

    #[test]
    fn height_of_text_does_not_depend_on_its_horizontal_scale() {
        // Quarter points from 6 to 30, under `Tz` and per-letter stretching.
        for size in (24..=120).map(|quarters| f64::from(quarters) / 4.0) {
            for scale in (60..=160).map(|percent| f64::from(percent) / 100.0) {
                let em = size / 1000.0;
                let to_page = Affine::new([em * scale, 0.0, 0.0, em, 0.0, 0.0]);

                assert_eq!(key(height_of(to_page)), key(size), "{size} pt at {scale}");
            }
        }
    }
}
