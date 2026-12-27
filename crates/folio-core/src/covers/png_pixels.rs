//! A PNG decoded for its cover in one buffer of 8-bit opaque pixels, as its
//! conversion to JPEG reads it (spec 08).

use std::io::Cursor;

use image::{DynamicImage, GrayImage, RgbImage};
use png::{ColorType, Decoder, DecodingError, Limits, Reader, Transformations};

use crate::images::within_limit;
use crate::writers::over_white;

/// What the decoder may allocate besides the pixels, mostly for the chunks
/// around them.
const CHUNK_BYTES: usize = 16 << 20;

type PngReader<'a> = Reader<Cursor<&'a [u8]>>;

/// The pixels and the color profile of a picture.
pub(super) type Picture = (DynamicImage, Option<Vec<u8>>);

/// The pixels of the PNG `bytes`, over white; `None`, without decoding them,
/// when there are more than the app opens.
pub(super) fn decode(bytes: &[u8]) -> Result<Option<Picture>, DecodingError> {
    let mut decoder = Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    decoder.set_limits(Limits { bytes: CHUNK_BYTES });
    decoder.set_ignore_text_chunk(true);
    let reader = decoder.read_info()?;
    if within_limit(reader.info().size()).is_err() {
        return Ok(None);
    }
    let icc = reader.info().icc_profile.as_ref().map(|icc| icc.to_vec());
    Ok(frame(reader)?.map(|pixels| (pixels, icc)))
}

fn frame(mut reader: PngReader) -> Result<Option<DynamicImage>, DecodingError> {
    let Some(size) = reader.output_buffer_size() else {
        return Ok(None);
    };
    let mut pixels = vec![0; size];
    let frame = reader.next_frame(&mut pixels)?;
    pixels.truncate(frame.buffer_size());
    Ok(opaque(
        frame.color_type,
        (frame.width, frame.height),
        pixels,
    ))
}

/// The 8-bit `pixels` as an image without transparency, in the same buffer.
fn opaque(color: ColorType, size: (u32, u32), pixels: Vec<u8>) -> Option<DynamicImage> {
    let gray = |pixels| GrayImage::from_raw(size.0, size.1, pixels).map(DynamicImage::from);
    let rgb = |pixels| RgbImage::from_raw(size.0, size.1, pixels).map(DynamicImage::from);
    match color {
        ColorType::Grayscale => gray(pixels),
        ColorType::GrayscaleAlpha => gray(over_white(pixels, 2)),
        ColorType::Rgba => rgb(over_white(pixels, 4)),
        // `EXPAND` leaves no palette, so what is left is RGB.
        ColorType::Rgb | ColorType::Indexed => rgb(pixels),
    }
}
