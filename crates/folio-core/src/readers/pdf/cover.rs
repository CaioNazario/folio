//! The cover of a PDF: its first page, for the book converted from it (spec
//! 08, "Capa") and for the library (spec 17, "Capas").

use hayro::RenderCache;
use hayro_interpret::InterpreterSettings;
use hayro_interpret::hayro_syntax::Pdf;

use crate::images::ExifTexts;
use crate::page_raster::{POINTS_PER_INCH, Raster, fit_scale, rasterize};
use crate::writers::{PageImage, write_page_jpeg};

/// How large a cover is drawn, in pixels.
#[derive(Debug, Clone, Copy)]
pub enum CoverSize {
    /// This high, in the page's proportion.
    Height(f64),
    /// As large as fits in a box of this width and height.
    Within(f64, f64),
}

/// The first page of `pdf` as a JPEG of `size`, or as large as the limits
/// allow; `None` when it cannot be drawn. The pixels are dropped on return.
pub fn cover_of(pdf: &Pdf, size: CoverSize) -> Option<Vec<u8>> {
    let (raster, dpi) = first_page(pdf, size)?;
    jpeg_of(&raster, dpi)
}

/// The pixels of the first page of `pdf` at `size`, or as large as the limits
/// allow, and the resolution they were drawn at.
pub fn first_page(pdf: &Pdf, size: CoverSize) -> Option<(Raster, f64)> {
    let page = pdf.pages().first()?;
    let (width, height) = page.render_dimensions();
    let (width, height) = (f64::from(width), f64::from(height));
    // Half a pixel over, so the truncated side is not one short.
    let dpi_of = |pixels: f64, points: f64| (pixels + 0.5) / points * POINTS_PER_INCH;
    let dpi = match size {
        CoverSize::Height(pixels) => dpi_of(pixels, height),
        CoverSize::Within(across, down) => dpi_of(across, width).min(dpi_of(down, height)),
    };
    let scale = fit_scale(width, height, dpi);
    let cache = RenderCache::new();
    let raster = rasterize(page, &cache, &InterpreterSettings::default(), scale as f32);
    Some((raster, scale * POINTS_PER_INCH))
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
