//! PNG → JPEG with the least loss the format allows: quality 100, no color
//! subsampling, transparency over white (spec 08, "Metadados de imagem").

mod exif_out;
mod metadata;
#[cfg(test)]
mod tests;
mod xmp_out;

use std::io::Cursor;

use image::ExtendedColorType::{L8, Rgb8};
use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder};
use png::{ColorType, DecodingError, Limits, Transformations};

pub(super) use exif_out::exif_from_texts;

/// `exif` when it fits in one APP1 segment (with its `Exif\0\0` header);
/// a larger one is left out, as the segment length would overflow.
pub(super) fn fitting_exif(exif: Vec<u8>) -> Option<Vec<u8>> {
    (exif.len() + 6 <= xmp_out::MAX_PAYLOAD).then_some(exif)
}
pub(super) use metadata::read_metadata as read_png_metadata;
use metadata::{PngMetadata, read_metadata};
use xmp_out::insert_xmp;

use super::ImageWriteError;
use super::density::jfif_density;
use crate::images::within_limit;

/// What the PNG decoder may allocate for chunks (the pixels are sized by the
/// header, which the pixel limit already bounds).
/// The longest side a JPEG frame can declare.
const MAX_JPEG_SIDE: u32 = 65_535;

/// What 255 `APP2` chunks hold, the most an ICC profile can span.
const MAX_ICC_BYTES: usize = 255 * 65_519;

const CHUNK_BYTES: usize = 512 << 20;

/// The JPEG of the PNG `bytes`. The pixel limit is checked on the header
/// before the pixels are decoded; the metadata is read from the same pass.
pub(crate) fn png_to_jpeg(bytes: &[u8]) -> Result<Vec<u8>, ImageWriteError> {
    check_header(bytes)?;
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    decoder.set_limits(Limits { bytes: CHUNK_BYTES });
    let mut reader = decoder.read_info().map_err(png_read_error)?;
    let (width, height) = reader.info().size();
    check_size((width, height))?;
    let mut pixels = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or(ImageWriteError::TooLarge)?
    ];
    let frame = reader.next_frame(&mut pixels).map_err(png_read_error)?;
    pixels.truncate(frame.buffer_size());
    let _ = reader.finish();
    let metadata = read_metadata(reader.info());
    let (color, pixels) = flatten(frame.color_type, pixels);
    encode_jpeg(&pixels, (width, height), color, &metadata)
        .map_err(|e| ImageWriteError::Write(e.to_string()))
}

/// Refuses the PNG whose header declares a size the JPEG cannot hold; a
/// header that cannot be read passes (the decoder reports it).
fn check_header(bytes: &[u8]) -> Result<(), ImageWriteError> {
    let size = imagesize::blob_size(bytes).ok();
    let size =
        size.and_then(|s| Some((u32::try_from(s.width).ok()?, u32::try_from(s.height).ok()?)));
    size.map_or(Ok(()), check_size)
}

/// Refuses a size above the pixel limit or a side the JPEG cannot hold.
fn check_size((width, height): (u32, u32)) -> Result<(), ImageWriteError> {
    let too_long = width.max(height) > MAX_JPEG_SIDE;
    if too_long || within_limit((width, height)).is_err() {
        return Err(ImageWriteError::TooLarge);
    }
    Ok(())
}

/// A decoding failure; the decoder's own limits mean the image is too big.
pub(super) fn png_read_error(error: DecodingError) -> ImageWriteError {
    match error {
        DecodingError::LimitsExceeded => ImageWriteError::TooLarge,
        other => ImageWriteError::Read(other.to_string()),
    }
}

/// The pixels as a JPEG at quality 100 (the encoder does not subsample).
fn encode_jpeg(
    pixels: &[u8],
    (width, height): (u32, u32),
    color: ExtendedColorType,
    metadata: &PngMetadata,
) -> image::ImageResult<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, 100);
    let exif = metadata
        .exif
        .clone()
        .or_else(|| exif_from_texts(&metadata.texts));
    if let Some(exif) = exif.and_then(fitting_exif) {
        let _ = encoder.set_exif_metadata(exif);
    }
    if let Some(density) = metadata.density.and_then(jfif_density) {
        encoder.set_pixel_density(density);
    }
    if let Some(icc) = matching_profile(metadata, color) {
        let _ = encoder.set_icc_profile(icc.to_vec());
    }
    encoder.write_image(pixels, width, height, color)?;
    Ok(match &metadata.xmp {
        Some(xmp) => insert_xmp(out, xmp),
        None => out,
    })
}

/// The 8-bit pixels over white: gray stays gray, anything else is RGB. The
/// alpha is mixed in the buffer itself.
fn flatten(color: ColorType, pixels: Vec<u8>) -> (ExtendedColorType, Vec<u8>) {
    match color {
        ColorType::Grayscale => (L8, pixels),
        ColorType::GrayscaleAlpha => (L8, over_white(pixels, 2)),
        ColorType::Rgba => (Rgb8, over_white(pixels, 4)),
        ColorType::Rgb | ColorType::Indexed => (Rgb8, pixels),
    }
}

/// Pixels of `stride` bytes (colors, then alpha) mixed with white and
/// stripped of the alpha, in the same buffer.
pub(crate) fn over_white(mut pixels: Vec<u8>, stride: usize) -> Vec<u8> {
    let mut written = 0;
    for at in (0..pixels.len()).step_by(stride) {
        let alpha = u32::from(pixels[at + stride - 1]);
        for channel in at..at + stride - 1 {
            pixels[written] = mix(u32::from(pixels[channel]), alpha);
            written += 1;
        }
    }
    pixels.truncate(written);
    pixels
}

/// `color` at opacity `alpha` (of 255) over white, rounded.
fn mix(color: u32, alpha: u32) -> u8 {
    ((color * alpha + 255 * (255 - alpha) + 127) / 255) as u8
}

/// The ICC profile when its color space is the one of the JPEG written.
fn matching_profile(metadata: &PngMetadata, color: ExtendedColorType) -> Option<&[u8]> {
    let space: &[u8] = match color {
        L8 => b"GRAY",
        _ => b"RGB ",
    };
    let icc = metadata.icc.as_deref()?;
    let fits = icc.len() <= MAX_ICC_BYTES;
    (fits && icc.get(16..20) == Some(space)).then_some(icc)
}
