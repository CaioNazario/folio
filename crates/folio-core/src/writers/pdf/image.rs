//! An image as a PDF of one page the size of the image (spec 08, "Imagem →
//! PDF"), written straight with krilla: the JPEG goes in as it is (its
//! bytes, `DCTDecode`) and the PNG with its bit depth and color profile.

use krilla::Document;
use krilla::error::KrillaError;
use krilla::geom::{Size, Transform};
use krilla::image::Image;
use krilla::metadata::{DateTime, Metadata};
use krilla::page::PageSettings;

use crate::documents::Format;
use crate::writers::{ImageFacts, ImageWriteError, image_facts};

/// The PDF of the JPEG `bytes`.
pub(crate) fn jpeg_to_pdf(bytes: Vec<u8>) -> Result<Vec<u8>, ImageWriteError> {
    image_pdf(bytes, Format::Jpeg)
}

/// The PDF of the PNG `bytes`.
pub(crate) fn png_to_pdf(bytes: Vec<u8>) -> Result<Vec<u8>, ImageWriteError> {
    image_pdf(bytes, Format::Png)
}

fn image_pdf(bytes: Vec<u8>, format: Format) -> Result<Vec<u8>, ImageWriteError> {
    let facts = image_facts(&bytes, format)?;
    let image = match format {
        Format::Png => Image::from_png(bytes.into(), false),
        _ => Image::from_jpeg(bytes.into(), false),
    };
    draw_page(image.map_err(ImageWriteError::Read)?, &facts)
}

/// A document of one page with `image` drawn whole, turned as the EXIF
/// orientation says, and the metadata of `facts`.
fn draw_page(image: Image, facts: &ImageFacts) -> Result<Vec<u8>, ImageWriteError> {
    let (width, height) = facts.points;
    let (page_width, page_height) = oriented(facts);
    let size = size_of(page_width, page_height)?;
    let mut document = Document::new();
    document.set_metadata(metadata(facts));
    let mut page = document.start_page_with(PageSettings::new(size));
    let mut surface = page.surface();
    surface.push_transform(&orientation_transform(facts.orientation, width, height));
    surface.draw_image(image, size_of(width, height)?);
    surface.pop();
    surface.finish();
    page.finish();
    document.finish().map_err(pdf_error)
}

fn size_of(width: f64, height: f64) -> Result<Size, ImageWriteError> {
    Size::from_wh(width as f32, height as f32)
        .ok_or_else(|| ImageWriteError::Write("the page has no size".to_string()))
}

/// The page size: the orientations 5 to 8 turn the image on its side.
fn oriented(facts: &ImageFacts) -> (f64, f64) {
    let (width, height) = facts.points;
    match facts.orientation {
        5..=8 => (height, width),
        _ => (width, height),
    }
}

/// The matrix that takes the stored image, `width` x `height` points with
/// the origin at the top left, to the page as the EXIF `orientation` shows it.
fn orientation_transform(orientation: u16, width: f64, height: f64) -> Transform {
    let (w, h) = (width as f32, height as f32);
    match orientation {
        2 => Transform::from_row(-1.0, 0.0, 0.0, 1.0, w, 0.0),
        3 => Transform::from_row(-1.0, 0.0, 0.0, -1.0, w, h),
        4 => Transform::from_row(1.0, 0.0, 0.0, -1.0, 0.0, h),
        5 => Transform::from_row(0.0, 1.0, 1.0, 0.0, 0.0, 0.0),
        6 => Transform::from_row(0.0, 1.0, -1.0, 0.0, h, 0.0),
        7 => Transform::from_row(0.0, -1.0, -1.0, 0.0, h, w),
        8 => Transform::from_row(0.0, -1.0, 1.0, 0.0, 0.0, w),
        _ => Transform::identity(),
    }
}

fn metadata(facts: &ImageFacts) -> Metadata {
    let mut metadata = Metadata::new();
    if let Some(title) = &facts.texts.title {
        metadata = metadata.title(title.clone());
    }
    if let Some(author) = &facts.texts.author {
        metadata = metadata.authors(vec![author.clone()]);
    }
    match facts.texts.created.as_deref().and_then(created_at) {
        Some(date) => metadata.creation_date(date),
        None => metadata,
    }
}

/// The EXIF date as the instant with the same numbers in UTC (spec 13).
fn created_at(iso: &str) -> Option<DateTime> {
    let date: jiff::civil::DateTime = iso.parse().ok()?;
    let year = u16::try_from(date.year()).ok()?;
    let part = |value: i8| u8::try_from(value).ok();
    Some(
        DateTime::new(year)
            .month(part(date.month())?)
            .day(part(date.day())?)
            .hour(part(date.hour())?)
            .minute(part(date.minute())?)
            .second(part(date.second())?)
            .utc_offset_hour(0),
    )
}

/// An image krilla cannot decode is a read failure; the rest, a write one.
fn pdf_error(error: KrillaError) -> ImageWriteError {
    match error {
        KrillaError::Image(_, _, reason) => ImageWriteError::Read(reason),
        other => ImageWriteError::Write(format!("{other:?}")),
    }
}

#[cfg(test)]
mod tests;
