//! Rendering a PDF page with hayro: the scale that fits the limits and the
//! opaque RGB pixels (spec 08, "PDF → JPG e PDF → PNG").

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::page::Page;
use hayro::vello_cpu::Pixmap;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::peniko::ImageAlphaType;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

use crate::images::MAX_MEGAPIXELS;

/// The resolution pages are rendered at.
pub(super) const DPI: f64 = 300.0;

/// hayro sizes the pixmap with `u16`, so a side cannot pass this.
const MAX_SIDE: f64 = 65_535.0;
const POINTS_PER_INCH: f64 = 72.0;

/// A rendered page: `width` × `height` opaque RGB pixels.
pub(crate) struct Rendered {
    pub(crate) rgb: Vec<u8>,
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// The dots per inch the page was rendered at.
    pub(crate) dpi: f64,
}

/// The pixels per point for a page of `width` × `height` points: that of
/// [`DPI`], or the largest one that keeps the page within the megapixel
/// limit and the side limit.
pub(super) fn fit_scale(width: f64, height: f64) -> f64 {
    let wanted = DPI / POINTS_PER_INCH;
    let max_pixels = f64::from(MAX_MEGAPIXELS) * 1_000_000.0;
    let by_area = (max_pixels / (width * height)).sqrt();
    let by_side = MAX_SIDE / width.max(height);
    // A hair under the limit: the pixmap size is the truncated product.
    wanted.min(by_area * 0.9999).min(by_side * 0.9999)
}

/// The size in pixels hayro gives a page of `width` × `height` points at
/// `scale`: the truncated product, per side.
pub(super) fn pixel_size(width: f64, height: f64, scale: f64) -> (u32, u32) {
    ((width * scale) as u32, (height * scale) as u32)
}

/// `page` rendered over opaque white, as RGB; none when the page has no
/// pixel to draw at the scale that fits it (nothing is rendered then).
pub(crate) fn render_page<'a>(
    page: &'a Page<'a>,
    cache: &RenderCache<'a>,
    settings: &InterpreterSettings,
    max_width: f64,
) -> Option<Rendered> {
    let (width, height) = page.render_dimensions();
    let (width, height) = (f64::from(width), f64::from(height));
    let scale = fit_scale(width, height).min(max_width / width);
    if pixel_size(width, height, scale).0 == 0 || pixel_size(width, height, scale).1 == 0 {
        return None;
    }
    let pixmap = rasterize(page, cache, settings, scale as f32);
    let (width, height) = (u32::from(pixmap.width()), u32::from(pixmap.height()));
    let rgba = pixmap.take_rgba8(ImageAlphaType::AlphaPremultiplied);
    Some(Rendered {
        rgb: into_rgb(rgba, width * height),
        width,
        height,
        dpi: scale * POINTS_PER_INCH,
    })
}

fn rasterize<'a>(
    page: &'a Page<'a>,
    cache: &RenderCache<'a>,
    settings: &InterpreterSettings,
    scale: f32,
) -> Pixmap {
    let pixmap = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: WHITE,
    };
    render(page, cache, settings, &RenderSettings::default(), &pixmap)
}

/// The RGB of the opaque RGBA `pixels`, packed into the same buffer so the
/// page is never in memory twice.
fn into_rgb(mut pixels: Vec<u8>, count: u32) -> Vec<u8> {
    let count = count as usize;
    for i in 0..count {
        pixels.copy_within(i * 4..i * 4 + 3, i * 3);
    }
    pixels.truncate(count * 3);
    pixels
}
