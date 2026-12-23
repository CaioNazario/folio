//! Scaling an image down to a cover and encoding it as a JPEG.

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbImage};

use super::MAX_WIDTH;
use crate::images::check_blob_limit;
use crate::{Error, Result};

const QUALITY: u8 = 85;

/// The cover of the JPEG or PNG `bytes`: at most [`MAX_WIDTH`] wide, turned
/// as the EXIF of a JPEG says, transparency over white.
pub(super) fn thumbnail(bytes: &[u8]) -> Result<Vec<u8>> {
    check_blob_limit(bytes)?;
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| Error::Unreadable)?;
    let is_jpeg = reader.format() == Some(ImageFormat::Jpeg);
    let mut decoder = reader.into_decoder().map_err(|_| Error::Unreadable)?;
    let orientation = match is_jpeg {
        true => decoder.orientation().map_err(|_| Error::Unreadable)?,
        false => Orientation::NoTransforms,
    };
    let decoded = DynamicImage::from_decoder(decoder).map_err(|_| Error::Unreadable)?;
    let mut small = shrink(decoded, orientation);
    small.apply_orientation(orientation);
    encode(&over_white(small))
}

/// Shrinks before turning, so the full image is never copied.
fn shrink(image: DynamicImage, orientation: Orientation) -> DynamicImage {
    use Orientation::{Rotate90, Rotate90FlipH, Rotate270, Rotate270FlipH};
    let sideways = matches!(
        orientation,
        Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH
    );
    let shown_width = if sideways {
        image.height()
    } else {
        image.width()
    };
    if shown_width <= MAX_WIDTH {
        return image;
    }
    match sideways {
        true => image.thumbnail(u32::MAX, MAX_WIDTH),
        false => image.thumbnail(MAX_WIDTH, u32::MAX),
    }
}

fn over_white(image: DynamicImage) -> RgbImage {
    if !image.color().has_alpha() {
        return image.into_rgb8();
    }
    let rgba = image.into_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let blend = |c: u8| {
            let alpha = u16::from(a);
            ((u16::from(c) * alpha + 255 * (255 - alpha)) / 255) as u8
        };
        image::Rgb([blend(r), blend(g), blend(b)])
    })
}

/// The JPEG of the opaque RGB pixels of a rendered page.
pub(super) fn encode_rgb(rgb: Vec<u8>, width: u32, height: u32) -> Result<Vec<u8>> {
    let image = RgbImage::from_raw(width, height, rgb).ok_or(Error::Unreadable)?;
    encode(&image)
}

fn encode(image: &RgbImage) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut out, QUALITY);
    image
        .write_with_encoder(encoder)
        .map_err(|_| Error::Unreadable)?;
    Ok(out)
}
