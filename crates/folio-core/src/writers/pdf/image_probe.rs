//! For the tests: the page boxes and the image streams of a PDF, as the PDF
//! reader's interpreter sees them.

use hayro_interpret::font::GlyphRun;
use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::hayro_syntax::object::{Array, Name};
use hayro_interpret::hayro_syntax::page::Rotation;
use hayro_interpret::kurbo::{Affine, BezPath, Rect};
use hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, SoftMask, interpret_page,
};

/// One image drawn on a page.
#[derive(Debug, Default)]
pub struct ProbeImage {
    pub filters: String,
    /// The stream as it is in the file, before any filter.
    pub raw: Vec<u8>,
    /// The stream after its non-image filters.
    pub decoded: Option<Vec<u8>>,
    pub has_icc_profile: bool,
    pub bits_per_component: Option<u32>,
    /// The matrix that places the unit square of the image on the page.
    pub transform: [f64; 6],
}

/// The first page of a PDF and the images drawn on it.
#[derive(Debug, Default)]
pub struct Probe {
    pub media_box: (f64, f64),
    pub rotation: u32,
    pub images: Vec<ProbeImage>,
}

pub fn probe(pdf: &[u8]) -> Probe {
    let Ok(pdf) = Pdf::new(pdf.to_vec()) else {
        return Probe::default();
    };
    let page = &pdf.pages()[0];
    let media = page.media_box();
    let mut probe = Probe {
        media_box: (media.width(), media.height()),
        rotation: rotation_degrees(page.rotation()),
        images: Vec::new(),
    };
    let (width, height) = page.render_dimensions();
    let area = Rect::new(0.0, 0.0, f64::from(width), f64::from(height));
    let cache = InterpreterCache::new();
    let settings = InterpreterSettings::default();
    let mut context = Context::new(Affine::IDENTITY, area, &cache, page.xref(), settings);
    interpret_page(page, &mut context, &mut probe);
    probe
}

fn rotation_degrees(rotation: Rotation) -> u32 {
    match rotation {
        Rotation::None => 0,
        Rotation::Horizontal => 90,
        Rotation::Flipped => 180,
        Rotation::FlippedHorizontal => 270,
    }
}

fn has_icc_profile(image: &Image<'_, '_>) -> bool {
    let Image::Raster(raster) = image else {
        return false;
    };
    let space = raster.stream().dict().get::<Array<'_>>(b"ColorSpace");
    space.is_some_and(|array| {
        array
            .iter::<Name<'_>>()
            .any(|name| name.as_ref() == b"ICCBased")
    })
}

impl<'a> Device<'a> for Probe {
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}

    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        let Image::Raster(raster) = &image else {
            return;
        };
        let stream = raster.stream();
        self.images.push(ProbeImage {
            filters: format!("{:?}", stream.filters()),
            raw: stream.raw_data().to_vec(),
            decoded: stream.decoded_data().ok().map(|data| data.to_vec()),
            has_icc_profile: has_icc_profile(&image),
            bits_per_component: stream.dict().get::<u32>(b"BitsPerComponent"),
            transform: props.transform.as_coeffs(),
        });
    }

    fn draw_glyph_run(&mut self, _: &GlyphRun<'_, 'a>, _: DrawProps<'a>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}
