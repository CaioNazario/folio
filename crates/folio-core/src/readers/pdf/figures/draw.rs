//! The part of a page a figure takes, drawn as a PNG.

use hayro::RenderCache;
use hayro_interpret::InterpreterSettings;
use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::kurbo::Rect;
use png::{BitDepth, ColorType, Encoder};

use crate::page_raster::{Raster, fit_scale, rasterize};
use crate::readers::pdf::images::PageImage;

/// The resolution figures are drawn at.
const DPI: f64 = 200.0;
/// The room kept around a figure, in points.
const PADDING: f64 = 2.0;

pub struct Drawer<'a> {
    pdf: &'a Pdf,
}

impl<'a> Drawer<'a> {
    pub fn new(pdf: &'a Pdf) -> Self {
        Self { pdf }
    }

    /// The image of each of `regions` of the page at `index`, `None` for one
    /// with no pixel. The page is drawn once, and dropped on return.
    pub fn draw(&self, index: usize, regions: &[Rect]) -> Vec<Option<PageImage>> {
        let Some(page) = self.pdf.pages().get(index) else {
            return Vec::new();
        };
        let (width, height) = page.render_dimensions();
        let scale = fit_scale(f64::from(width), f64::from(height), DPI);
        let cache = RenderCache::new();
        let settings = InterpreterSettings::default();
        let raster = rasterize(page, &cache, &settings, scale as f32);
        let image = |region: &Rect| image_of(&raster, *region, scale);
        regions.iter().map(image).collect()
    }
}

fn image_of(raster: &Raster, region: Rect, scale: f64) -> Option<PageImage> {
    let area = region.inflate(PADDING, PADDING);
    let pixel = |point: f64, most: u32| (point * scale).round().clamp(0.0, f64::from(most)) as u32;
    let (left, top) = (pixel(area.x0, raster.width), pixel(area.y0, raster.height));
    let width = pixel(area.width(), raster.width - left);
    let height = pixel(area.height(), raster.height - top);
    Some(PageImage {
        after: 0,
        width: area.width(),
        height: area.height(),
        bytes: png_of(raster, [left, top, width, height])?,
        mime: "image/png",
        area: region,
        alt: String::new(),
    })
}

/// The `[left, top, width, height]` pixels of `raster` as a PNG.
fn png_of(raster: &Raster, [left, top, width, height]: [u32; 4]) -> Option<Vec<u8>> {
    let row = |y: u32| {
        let start = ((top + y) * raster.width + left) as usize * 3;
        &raster.rgb[start..start + width as usize * 3]
    };
    let pixels: Vec<u8> = (0..height).flat_map(row).copied().collect();
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, width, height);
    encoder.set_color(ColorType::Rgb);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&pixels).ok()?;
    writer.finish().ok()?;
    Some(bytes)
}
