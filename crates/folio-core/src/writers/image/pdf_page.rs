//! The image of a rendered PDF page: opaque RGB pixels as a PNG or a JPEG
//! at quality 100, with the title, author and date of the PDF and the
//! density the page was rendered at (spec 08, "PDF → JPG e PDF → PNG").

use std::io::Write;

use image::codecs::jpeg::{JpegEncoder, PixelDensity, PixelDensityUnit};
use image::{ExtendedColorType, ImageEncoder};

use super::ImageWriteError;
use super::png_to_jpeg::{exif_from_texts, fitting_exif};
use super::texts::add_texts;
use crate::images::ExifTexts;

const INCH_IN_METERS: f64 = 0.0254;

/// A rendered page: `width` × `height` RGB pixels, `dpi` dots per inch.
pub(crate) struct PageImage<'a> {
    pub rgb: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub dpi: f64,
    pub texts: &'a ExifTexts,
}

/// The page as a PNG: texts in `tEXt`/`iTXt`, density in `pHYs`.
pub(crate) fn write_page_png(out: impl Write, page: &PageImage) -> Result<(), ImageWriteError> {
    let mut info = png::Info::with_size(page.width, page.height);
    info.color_type = png::ColorType::Rgb;
    info.bit_depth = png::BitDepth::Eight;
    let per_meter = (page.dpi / INCH_IN_METERS).round() as u32;
    info.pixel_dims = Some(png::PixelDimensions {
        xppu: per_meter,
        yppu: per_meter,
        unit: png::Unit::Meter,
    });
    add_texts(&mut info, page.texts);
    let mut writer = png::Encoder::with_info(out, info)
        .and_then(png::Encoder::write_header)
        .map_err(write_error)?;
    writer.write_image_data(page.rgb).map_err(write_error)?;
    writer.finish().map_err(write_error)
}

/// The page as a JPEG at quality 100 (the encoder does not subsample):
/// texts in EXIF, density in JFIF.
pub(crate) fn write_page_jpeg(out: impl Write, page: &PageImage) -> Result<(), ImageWriteError> {
    let mut encoder = JpegEncoder::new_with_quality(out, 100);
    if let Some(exif) = exif_from_texts(page.texts).and_then(fitting_exif) {
        let _ = encoder.set_exif_metadata(exif);
    }
    let dpi = page.dpi.round().clamp(1.0, f64::from(u16::MAX)) as u16;
    encoder.set_pixel_density(PixelDensity {
        density: (dpi, dpi),
        unit: PixelDensityUnit::Inches,
    });
    encoder
        .write_image(page.rgb, page.width, page.height, ExtendedColorType::Rgb8)
        .map_err(write_error)
}

fn write_error(error: impl std::fmt::Display) -> ImageWriteError {
    ImageWriteError::Write(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_with_huge_title_writes_valid_jpeg_without_exif() {
        let texts = ExifTexts {
            title: Some("t".repeat(70_000)),
            author: Some("Ana".to_string()),
            created: None,
        };
        let page = PageImage {
            rgb: &[255; 8 * 8 * 3],
            width: 8,
            height: 8,
            dpi: 300.0,
            texts: &texts,
        };
        let mut out = Vec::new();

        write_page_jpeg(&mut out, &page).unwrap();

        let decoded = image::load_from_memory(&out).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (8, 8));
        assert!(out.windows(6).all(|w| w != b"Exif\0\0"));
    }
}
