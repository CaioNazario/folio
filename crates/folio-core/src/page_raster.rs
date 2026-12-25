//! A PDF page rasterized by hayro, as opaque RGB pixels.

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::page::Page;
use hayro::vello_cpu::Pixmap;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::peniko::ImageAlphaType;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

use crate::images::MAX_MEGAPIXELS;

/// hayro sizes the pixmap with `u16`, so a side cannot pass this.
const MAX_SIDE: f64 = 65_535.0;
pub const POINTS_PER_INCH: f64 = 72.0;

/// `width` × `height` opaque RGB pixels.
pub struct Raster {
    pub rgb: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Pixels per point for a `width` × `height` point page: that of `dpi`, or
/// the largest one that keeps the page within the megapixel limit and the
/// side limit.
pub fn fit_scale(width: f64, height: f64, dpi: f64) -> f64 {
    let wanted = dpi / POINTS_PER_INCH;
    let max_pixels = f64::from(MAX_MEGAPIXELS) * 1_000_000.0;
    let by_area = (max_pixels / (width * height)).sqrt();
    let by_side = MAX_SIDE / width.max(height);
    // A hair under the limit: the pixmap size is the truncated product.
    wanted.min(by_area * 0.9999).min(by_side * 0.9999)
}

/// `page` rendered over opaque white at `scale` pixels per point.
pub fn rasterize<'a>(
    page: &'a Page<'a>,
    cache: &RenderCache<'a>,
    settings: &InterpreterSettings,
    scale: f32,
) -> Raster {
    let pixmap = pixmap_of(page, cache, settings, scale);
    let (width, height) = (u32::from(pixmap.width()), u32::from(pixmap.height()));
    let rgba = pixmap.take_rgba8(ImageAlphaType::AlphaPremultiplied);
    Raster {
        rgb: into_rgb(rgba, width * height),
        width,
        height,
    }
}

fn pixmap_of<'a>(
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
