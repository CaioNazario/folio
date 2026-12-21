//! What the PDF writer needs to know about an image without decoding its
//! pixels: the size on the page, the orientation and the texts (spec 08,
//! "Imagem → PDF").

use std::io::Cursor;

use image::ImageDecoder;
use image::codecs::jpeg::JpegDecoder;
use png::{Limits, Unit};

use super::density::Density;
use super::jpeg_segments::read_metadata as read_jpeg_metadata;
use super::png_to_jpeg::{png_read_error, read_png_metadata};
use super::{ImageWriteError, read_error};
use crate::documents::Format;
use crate::images::{ExifTexts, check_blob_limit, read_texts, within_limit};

const POINTS_PER_INCH: f64 = 72.0;
const INCH_IN_METERS: f64 = 0.0254;
/// The largest side of a PDF page, in points.
const MAX_PAGE_POINTS: f64 = 14_400.0;
/// The smallest side of a PDF page, in points.
const MIN_PAGE_POINTS: f64 = 3.0;

/// The facts of one image.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct ImageFacts {
    /// The size of the stored image on the page, in points.
    pub points: (f64, f64),
    /// The EXIF orientation, 1 when there is none.
    pub orientation: u16,
    pub texts: ExifTexts,
}

/// The facts of the JPEG or PNG `bytes`; the size is checked against the
/// pixel limit before anything is decoded.
pub(crate) fn image_facts(bytes: &[u8], format: Format) -> Result<ImageFacts, ImageWriteError> {
    match format {
        Format::Png => png_facts(bytes),
        _ => jpeg_facts(bytes),
    }
}

/// The longest side the PDF writer's JPEG decoder accepts.
const MAX_JPEG_SIDE: u32 = 16_384;

/// Refuses, from the header alone, a JPEG above the pixel limit or with a
/// side the PDF writer cannot read; an unreadable header passes.
fn check_jpeg_header(bytes: &[u8]) -> Result<(), ImageWriteError> {
    let Ok(size) = imagesize::blob_size(bytes) else {
        return Ok(());
    };
    let side = |pixels: usize| u32::try_from(pixels).unwrap_or(u32::MAX);
    let (width, height) = (side(size.width), side(size.height));
    within_limit((width, height)).map_err(|_| ImageWriteError::TooLarge)?;
    if width.max(height) > MAX_JPEG_SIDE {
        return Err(ImageWriteError::TooLarge);
    }
    Ok(())
}

fn jpeg_facts(bytes: &[u8]) -> Result<ImageFacts, ImageWriteError> {
    check_jpeg_header(bytes)?;
    let decoder = JpegDecoder::new(Cursor::new(bytes)).map_err(read_error)?;
    let size = decoder.dimensions();
    within_limit(size).map_err(|_| ImageWriteError::TooLarge)?;
    let metadata = read_jpeg_metadata(bytes);
    let exif = metadata.exif.as_deref();
    Ok(ImageFacts {
        points: page_points(size, metadata.density),
        orientation: exif.and_then(orientation).unwrap_or(1),
        texts: exif.map(read_texts).unwrap_or_default(),
    })
}

/// The header and the chunks around the pixels; the pixels are not decoded
/// here (the PDF writer decodes them once).
fn png_facts(bytes: &[u8]) -> Result<ImageFacts, ImageWriteError> {
    check_blob_limit(bytes).map_err(|_| ImageWriteError::TooLarge)?;
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    // The PDF writer opens the PNG with the default limits, so this does too.
    decoder.set_limits(Limits::default());
    let mut reader = decoder.read_info().map_err(png_read_error)?;
    let size = reader.info().size();
    within_limit(size).map_err(|_| ImageWriteError::TooLarge)?;
    reader.finish().map_err(png_read_error)?;
    let metadata = read_png_metadata(reader.info());
    Ok(ImageFacts {
        points: page_points(size, metadata.density.and_then(png_density)),
        orientation: metadata.exif.as_deref().and_then(orientation).unwrap_or(1),
        texts: metadata.texts,
    })
}

/// The `pHYs` density, none when an axis is 0.
fn png_density(dims: png::PixelDimensions) -> Option<Density> {
    let (x, y, unit) = (dims.xppu, dims.yppu, dims.unit);
    (x > 0 && y > 0).then_some(Density {
        x,
        y,
        unit,
        inch: None,
    })
}

/// The EXIF orientation of the TIFF `tiff`.
fn orientation(tiff: &[u8]) -> Option<u16> {
    let exif = exif::Reader::new().read_raw(tiff.to_vec()).ok()?;
    let field = exif.get_field(exif::Tag::Orientation, exif::In::PRIMARY)?;
    field.value.get_uint(0).and_then(|v| u16::try_from(v).ok())
}

/// The size in points. Without a measured density 1 pixel is 1 point (72
/// dpi); a density without a unit only gives the pixel's aspect ratio. A
/// page above the PDF limit is scaled down, keeping its proportion, and no
/// side ends below the PDF minimum.
fn page_points((width, height): (u32, u32), density: Option<Density>) -> (f64, f64) {
    let (x, y) = density
        .filter(|d| d.x > 0 && d.y > 0)
        .map_or((None, None), axes);
    let side = |pixels: u32, inch: Option<f64>| match inch {
        Some(dpi) => f64::from(pixels) * POINTS_PER_INCH / dpi,
        None => f64::from(pixels),
    };
    let ratio = density.filter(|d| d.unit != Unit::Meter && d.inch.is_none());
    let stretch = ratio.map_or(1.0, |d| f64::from(d.y) / f64::from(d.x));
    let (width, height) = (side(width, x) * stretch, side(height, y));
    let scale = (MAX_PAGE_POINTS / width.max(height)).min(1.0);
    (
        (width * scale).max(MIN_PAGE_POINTS),
        (height * scale).max(MIN_PAGE_POINTS),
    )
}

/// The pixels per inch of each axis, when the density measures them.
fn axes(density: Density) -> (Option<f64>, Option<f64>) {
    if let Some((x, y)) = density.inch {
        return (Some(x), Some(y));
    }
    if density.unit != Unit::Meter {
        return (None, None);
    }
    let per_inch = |meter: u32| f64::from(meter) * INCH_IN_METERS;
    (Some(per_inch(density.x)), Some(per_inch(density.y)))
}
