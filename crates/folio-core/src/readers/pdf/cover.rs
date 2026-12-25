//! The cover of a book: the first page of its PDF (spec 08, "Capa").

use hayro::RenderCache;
use hayro_interpret::InterpreterSettings;
use hayro_interpret::hayro_syntax::Pdf;

use crate::images::ExifTexts;
use crate::page_raster::{POINTS_PER_INCH, Raster, fit_scale, rasterize};
use crate::writers::{PageImage, write_page_jpeg};

/// The height of a cover, in pixels.
const HEIGHT: f64 = 1600.0;

/// The first page of `pdf` as a JPEG [`HEIGHT`] pixels high, or as large as
/// the limits allow; `None` when it cannot be drawn. The pixels are dropped
/// on return.
pub fn cover_of(pdf: &Pdf) -> Option<Vec<u8>> {
    let page = pdf.pages().first()?;
    let (width, height) = page.render_dimensions();
    let (width, height) = (f64::from(width), f64::from(height));
    // Half a pixel over, so the truncated height is not one short.
    let dpi = (HEIGHT + 0.5) / height * POINTS_PER_INCH;
    let scale = fit_scale(width, height, dpi);
    let cache = RenderCache::new();
    let raster = rasterize(page, &cache, &InterpreterSettings::default(), scale as f32);
    jpeg_of(&raster, scale * POINTS_PER_INCH)
}

fn jpeg_of(raster: &Raster, dpi: f64) -> Option<Vec<u8>> {
    let page = PageImage {
        rgb: &raster.rgb,
        width: raster.width,
        height: raster.height,
        dpi,
        texts: &ExifTexts::default(),
    };
    let mut jpeg = Vec::new();
    write_page_jpeg(&mut jpeg, &page).ok()?;
    Some(jpeg)
}
