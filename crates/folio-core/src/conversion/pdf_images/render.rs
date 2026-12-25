//! Rendering a PDF page with hayro: the scale that fits the limits and the
//! opaque RGB pixels (spec 08, "PDF → JPG e PDF → PNG").

use hayro::RenderCache;
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::page::Page;

use crate::page_raster::{self, POINTS_PER_INCH, Raster, rasterize};

/// The resolution pages are rendered at.
pub(super) const DPI: f64 = 300.0;

/// A rendered page: `width` × `height` opaque RGB pixels.
pub(super) struct Rendered {
    pub rgb: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// The resolution of the pixels: [`DPI`], or less when the page had to
    /// shrink to fit.
    pub dpi: f64,
}

/// Pixels per point for a `width` × `height` point page: that of [`DPI`], or
/// the largest one that fits the limits.
pub(super) fn fit_scale(width: f64, height: f64) -> f64 {
    page_raster::fit_scale(width, height, DPI)
}

/// The size in pixels hayro gives a page of `width` × `height` points at
/// `scale`: the truncated product, per side.
pub(super) fn pixel_size(width: f64, height: f64, scale: f64) -> (u32, u32) {
    ((width * scale) as u32, (height * scale) as u32)
}

/// `page` rendered over opaque white, as RGB; none when the page has no
/// pixel to draw at the scale that fits it (nothing is rendered then).
pub(super) fn render_page<'a>(
    page: &'a Page<'a>,
    cache: &RenderCache<'a>,
    settings: &InterpreterSettings,
) -> Option<Rendered> {
    let (width, height) = page.render_dimensions();
    let (width, height) = (f64::from(width), f64::from(height));
    let scale = fit_scale(width, height);
    if pixel_size(width, height, scale).0 == 0 || pixel_size(width, height, scale).1 == 0 {
        return None;
    }
    let Raster { rgb, width, height } = rasterize(page, cache, settings, scale as f32);
    Some(Rendered {
        rgb,
        width,
        height,
        dpi: scale * POINTS_PER_INCH,
    })
}
