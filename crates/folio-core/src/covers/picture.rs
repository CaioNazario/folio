//! A JPEG or PNG redrawn as a cover.

use std::io::Cursor;

use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, RgbImage};

use ::png::DecodingError;

use super::{HEIGHT, WIDTH, jpeg, png_pixels};
use crate::images::{exif_of, within_limit};
use crate::readers::ReadError;

/// A decoded picture: its pixels, how they are turned and their color profile.
struct Decoded {
    pixels: DynamicImage,
    orientation: Orientation,
    icc: Option<Vec<u8>>,
}

/// The image `bytes` as a JPEG; `None` when its content is not a JPEG or PNG,
/// or its header declares more pixels than the app opens.
pub(super) fn cover_of(bytes: &[u8]) -> Result<Option<Vec<u8>>, ReadError> {
    let decoded = match image::guess_format(bytes).map_err(failed)? {
        ImageFormat::Jpeg => decode_jpeg(bytes).map_err(failed)?,
        ImageFormat::Png => decode_png(bytes).map_err(failed)?,
        _ => None,
    };
    Ok(decoded.and_then(|decoded| {
        let rgb = fitted(decoded.pixels, decoded.orientation);
        jpeg::encode(&rgb, rgb.dimensions(), decoded.icc)
    }))
}

/// The JPEG `bytes`; `None`, without decoding them, when there are more pixels
/// than the app opens.
fn decode_jpeg(bytes: &[u8]) -> Result<Option<Decoded>, ImageError> {
    let reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Jpeg);
    let mut decoder = reader.into_decoder()?;
    if within_limit(decoder.dimensions()).is_err() {
        return Ok(None);
    }
    let icc = decoder.icc_profile()?;
    Ok(Some(Decoded {
        pixels: DynamicImage::from_decoder(decoder)?,
        orientation: orientation_of(bytes),
        icc,
    }))
}

/// How the JPEG `bytes` is turned, read as the rest of the app reads it (spec
/// 13).
fn orientation_of(bytes: &[u8]) -> Orientation {
    let orientation = exif_of(&mut Cursor::new(bytes)).orientation;
    let orientation = orientation.and_then(|value| u8::try_from(value).ok());
    let orientation = orientation.and_then(Orientation::from_exif);
    orientation.unwrap_or(Orientation::NoTransforms)
}

fn decode_png(bytes: &[u8]) -> Result<Option<Decoded>, DecodingError> {
    let picture = png_pixels::decode(bytes)?;
    // Only the EXIF of a JPEG counts, as on the stage (spec 13).
    Ok(picture.map(|(pixels, icc)| Decoded {
        pixels,
        orientation: Orientation::NoTransforms,
        icc,
    }))
}

/// `decoded` as the cover shows it: shrunk first and turned last, so only the
/// small picture is copied.
fn fitted(decoded: DynamicImage, orientation: Orientation) -> RgbImage {
    let mut small = shrunk(decoded, swaps_sides(orientation));
    small.apply_orientation(orientation);
    small.into_rgb8()
}

fn failed(error: impl std::fmt::Display) -> ReadError {
    ReadError::Failed(error.to_string())
}

/// Whether what is shown as the width is stored as the height.
fn swaps_sides(orientation: Orientation) -> bool {
    use Orientation::{Rotate90, Rotate90FlipH, Rotate270, Rotate270FlipH};
    matches!(
        orientation,
        Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH
    )
}

/// `image` shrunk whole, in its own proportion, so that it is shown within
/// [`WIDTH`] × [`HEIGHT`] pixels; `sideways` says its height is what will be
/// shown as the width.
fn shrunk(image: DynamicImage, sideways: bool) -> DynamicImage {
    let (width, height) = (image.width(), image.height());
    let (across, down) = if sideways {
        (height, width)
    } else {
        (width, height)
    };
    if across <= WIDTH && down <= HEIGHT {
        return image;
    }
    // The side that is further over its limit sets the scale.
    let by_width = u64::from(across) * u64::from(HEIGHT) >= u64::from(down) * u64::from(WIDTH);
    let (limit, over) = if by_width {
        (WIDTH, across)
    } else {
        (HEIGHT, down)
    };
    let scaled = |side: u32| {
        let scaled = (u64::from(side) * u64::from(limit) + u64::from(over) / 2) / u64::from(over);
        // Never above `side`, so it fits in a `u32`.
        scaled.max(1) as u32
    };
    image.thumbnail_exact(scaled(width), scaled(height))
}
