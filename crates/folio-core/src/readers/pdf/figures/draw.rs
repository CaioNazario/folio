//! The part of a page a figure takes, drawn as a PNG.

use hayro::RenderCache;
use hayro_interpret::InterpreterSettings;
use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::kurbo::Rect;
use png::{BitDepth, ColorType, Encoder, PixelDimensions, Unit};

use crate::page_raster::{POINTS_PER_INCH, Raster, fit_scale, rasterize};
use crate::readers::pdf::images::PageImage;

/// The resolution figures are drawn at.
const DPI: f64 = 200.0;
/// The body size, in points, a formula is declared to be drawn for.
const TEXT_SIZE: f64 = 12.0;
const METERS_PER_INCH: f64 = 0.0254;
/// The room kept around a figure, in points.
const PADDING: f64 = 2.0;

/// A region to draw and, for a formula, the body size of the document.
pub type Cut = (Rect, Option<f64>);

pub struct Drawer<'a> {
    pdf: &'a Pdf,
}

impl<'a> Drawer<'a> {
    pub fn new(pdf: &'a Pdf) -> Self {
        Self { pdf }
    }

    /// The image of each of `cuts` of the page at `index`, `None` for one
    /// with no pixel. The page is drawn once, and dropped on return.
    pub fn draw(&self, index: usize, cuts: &[Cut]) -> Vec<Option<PageImage>> {
        let Some(page) = self.pdf.pages().get(index) else {
            return Vec::new();
        };
        let (width, height) = page.render_dimensions();
        let scale = fit_scale(f64::from(width), f64::from(height), DPI);
        let cache = RenderCache::new();
        let settings = InterpreterSettings::default();
        let raster = rasterize(page, &cache, &settings, scale as f32);
        let image = |cut: &Cut| image_of(&raster, *cut, scale);
        cuts.iter().map(image).collect()
    }
}

fn image_of(raster: &Raster, (region, size): Cut, scale: f64) -> Option<PageImage> {
    let area = region.inflate(PADDING, PADDING);
    let pixel = |point: f64, most: u32| (point * scale).round().clamp(0.0, f64::from(most)) as u32;
    let (left, top) = (pixel(area.x0, raster.width), pixel(area.y0, raster.height));
    let width = pixel(area.width(), raster.width - left);
    let height = pixel(area.height(), raster.height - top);
    Some(PageImage {
        after: 0,
        width: area.width(),
        height: area.height(),
        bytes: png_of(
            raster,
            [left, top, width, height],
            size.map(|s| density(scale, s)),
        )?,
        mime: "image/png",
        area: region,
        alt: String::new(),
    })
}

/// The pixels per meter a formula drawn at `scale` declares, so that a body
/// of `size` points is shown as one of 12.
fn density(scale: f64, size: f64) -> u32 {
    let per_inch = scale * POINTS_PER_INCH * size / TEXT_SIZE;
    (per_inch / METERS_PER_INCH).round() as u32
}

/// The `[left, top, width, height]` pixels of `raster` as a PNG.
fn png_of(
    raster: &Raster,
    [left, top, width, height]: [u32; 4],
    per_meter: Option<u32>,
) -> Option<Vec<u8>> {
    let row = |y: u32| {
        let start = ((top + y) * raster.width + left) as usize * 3;
        &raster.rgb[start..start + width as usize * 3]
    };
    let pixels: Vec<u8> = (0..height).flat_map(row).copied().collect();
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, width, height);
    encoder.set_color(ColorType::Rgb);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_pixel_dims(per_meter.map(|per_meter| PixelDimensions {
        xppu: per_meter,
        yppu: per_meter,
        unit: Unit::Meter,
    }));
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&pixels).ok()?;
    writer.finish().ok()?;
    Some(bytes)
}
