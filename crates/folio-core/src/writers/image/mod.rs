//! Image writers: a JPEG becomes a PNG and a PNG becomes a JPEG, with the
//! pixels and the metadata the target keeps (spec 08, "Metadados de
//! imagem"). Bytes in, bytes out; the disk is never touched.

mod density;
mod facts;
mod jpeg_segments;
mod pdf_page;
mod png_to_jpeg;
mod texts;

pub(crate) use facts::{ImageFacts, image_facts};
pub(crate) use pdf_page::{PageImage, write_page_jpeg, write_page_png};
pub(crate) use png_to_jpeg::{over_white, png_to_jpeg};

use std::borrow::Cow;

use std::io::Cursor;

use image::codecs::jpeg::JpegDecoder;
use image::{DynamicImage, ImageDecoder, ImageError};

use jpeg_segments::{JpegMetadata, read_metadata};
use texts::{add_texts, add_xmp};

use crate::images::{read_texts, within_limit};

/// Why an image could not be converted.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ImageWriteError {
    /// The source cannot be decoded.
    Read(String),
    /// The target cannot be encoded.
    Write(String),
    /// The image is too big to convert: the decoder or the target refused it.
    TooLarge,
}

/// The PNG with the decoded pixels of the JPEG `bytes` and its metadata.
/// The pixel limit is checked on the decoder's header, before the pixels.
pub(crate) fn jpeg_to_png(bytes: &[u8]) -> Result<Vec<u8>, ImageWriteError> {
    let decoder = JpegDecoder::new(Cursor::new(bytes)).map_err(read_error)?;
    if within_limit(decoder.dimensions()).is_err() {
        return Err(ImageWriteError::TooLarge);
    }
    let decoded = DynamicImage::from_decoder(decoder).map_err(read_error)?;
    encode_png(decoded, &read_metadata(bytes)).map_err(|e| ImageWriteError::Write(e.to_string()))
}

/// A decoding failure; the decoder's own limits mean the image is too big.
fn read_error(error: ImageError) -> ImageWriteError {
    match error {
        ImageError::Limits(_) => ImageWriteError::TooLarge,
        other => ImageWriteError::Read(other.to_string()),
    }
}

/// `decoded` as a PNG: gray stays gray, anything else is RGB.
fn encode_png(
    decoded: DynamicImage,
    metadata: &JpegMetadata,
) -> Result<Vec<u8>, png::EncodingError> {
    let (width, height) = (decoded.width(), decoded.height());
    let (color, pixels) = match decoded.color().has_color() {
        true => (png::ColorType::Rgb, decoded.into_rgb8().into_raw()),
        false => (png::ColorType::Grayscale, decoded.into_luma8().into_raw()),
    };
    let mut info = png::Info::with_size(width, height);
    info.color_type = color;
    info.bit_depth = png::BitDepth::Eight;
    add_metadata(&mut info, metadata);
    let mut out = Vec::new();
    let mut writer = png::Encoder::with_info(&mut out, info)?.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(out)
}

/// The EXIF, texts, XMP and color profile of the JPEG, as PNG chunks. The
/// profile goes only when its color space is the one of the PNG type.
fn add_metadata<'a>(info: &mut png::Info<'a>, metadata: &'a JpegMetadata) {
    info.exif_metadata = metadata.exif.as_deref().map(Cow::Borrowed);
    info.pixel_dims = metadata.density.map(|d| png::PixelDimensions {
        xppu: d.x,
        yppu: d.y,
        unit: d.unit,
    });
    if let Some(exif) = &metadata.exif {
        add_texts(info, &read_texts(exif));
    }
    if let Some(xmp) = &metadata.xmp {
        add_xmp(info, xmp);
    }
    let space: &[u8] = match info.color_type {
        png::ColorType::Grayscale => b"GRAY",
        _ => b"RGB ",
    };
    let icc = metadata.icc.as_deref();
    info.icc_profile = icc
        .filter(|profile| profile.get(16..20) == Some(space))
        .map(Cow::Borrowed);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::images::test_images::{Exif, app1, real_jpeg, tiff};
    use image::{ImageFormat, RgbImage};
    use std::io::Cursor;

    fn decoded(bytes: &[u8], format: ImageFormat) -> RgbImage {
        image::load_from_memory_with_format(bytes, format)
            .unwrap()
            .to_rgb8()
    }

    /// `jpeg` with the `segments` right after the SOI marker.
    pub(crate) fn with_segments(jpeg: &[u8], segments: &[Vec<u8>]) -> Vec<u8> {
        let mut out = jpeg[..2].to_vec();
        segments.iter().for_each(|s| out.extend_from_slice(s));
        out.extend_from_slice(&jpeg[2..]);
        out
    }

    pub(super) fn png_info(bytes: &[u8]) -> png::Info<'static> {
        let reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
        reader.info().clone()
    }

    #[test]
    fn jpg_to_png_copies_exif_into_exif_chunk() {
        let exif = Exif {
            orientation: Some(1),
            make: Some("ACME"),
            gps: true,
            ..Exif::default()
        };
        let tiff = tiff(&exif);
        let jpeg = with_segments(&real_jpeg(8, 8), &[app1(&tiff)]);

        let png = jpeg_to_png(&jpeg).unwrap();

        assert_eq!(png_info(&png).exif_metadata.unwrap().as_ref(), tiff);
    }

    /// A profile header declaring `space`, padded to `len` bytes.
    pub(crate) fn icc_profile(space: &[u8; 4], len: usize) -> Vec<u8> {
        let mut profile = (0..len).map(|i| (i % 251) as u8).collect::<Vec<_>>();
        profile[16..20].copy_from_slice(space);
        profile
    }

    /// The `APP2` segments carrying `profile`, split in two.
    pub(crate) fn icc_segments(profile: &[u8]) -> Vec<Vec<u8>> {
        let (first, second) = profile.split_at(profile.len() / 2);
        [first, second]
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let mut payload = b"ICC_PROFILE\0".to_vec();
                payload.extend_from_slice(&[i as u8 + 1, 2]);
                payload.extend_from_slice(part);
                let mut segment = vec![0xff, 0xe2];
                segment.extend_from_slice(&(payload.len() as u16 + 2).to_be_bytes());
                segment.extend(payload);
                segment
            })
            .collect()
    }

    #[test]
    fn jpg_to_png_copies_icc_profile() {
        let profile = icc_profile(b"RGB ", 400);
        let jpeg = with_segments(&real_jpeg(8, 8), &icc_segments(&profile));

        let png = jpg_png(&jpeg);

        assert_eq!(png_info(&png).icc_profile.unwrap().as_ref(), profile);
    }

    fn jpg_png(jpeg: &[u8]) -> Vec<u8> {
        jpeg_to_png(jpeg).unwrap()
    }

    fn text_of(info: &png::Info, key: &str) -> Option<String> {
        let latin1 = info.uncompressed_latin1_text.iter();
        let plain = latin1.filter(|c| c.keyword == key).map(|c| c.text.clone());
        let utf8 = info.utf8_text.iter().filter(|c| c.keyword == key);
        let utf8 = utf8.map(|c| c.get_text().unwrap());
        plain.chain(utf8).next()
    }

    #[test]
    fn jpg_to_png_maps_title_author_and_date_to_text_chunks() {
        let exif = Exif {
            description: Some("Praia"),
            artist: Some("Maria"),
            date: Some("2024:05:01 10:20:30"),
            ..Exif::default()
        };
        let jpeg = with_segments(&real_jpeg(8, 8), &[app1(&tiff(&exif))]);

        let info = png_info(&jpg_png(&jpeg));

        assert_eq!(text_of(&info, "Title").as_deref(), Some("Praia"));
        assert_eq!(text_of(&info, "Author").as_deref(), Some("Maria"));
        assert_eq!(
            text_of(&info, "Creation Time").as_deref(),
            Some("2024-05-01T10:20:30")
        );
    }

    #[test]
    fn jpg_to_png_keeps_orientation_in_exif_without_rotating_pixels() {
        let exif = Exif {
            orientation: Some(6),
            ..Exif::default()
        };
        let jpeg = with_segments(&real_jpeg(16, 8), &[app1(&tiff(&exif))]);

        let info = png_info(&jpg_png(&jpeg));

        assert_eq!((info.width, info.height), (16, 8));
        assert_eq!(orientation_of(info.exif_metadata.unwrap().as_ref()), 6);
    }

    fn orientation_of(tiff: &[u8]) -> u32 {
        let exif = exif::Reader::new().read_raw(tiff.to_vec()).unwrap();
        let field = exif.get_field(exif::Tag::Orientation, exif::In::PRIMARY);
        field.unwrap().value.get_uint(0).unwrap()
    }

    /// Made with `magick -size 16x12 gradient:red-blue -colorspace CMYK
    /// -quality 90 cmyk.jpg`.
    const CMYK_JPEG: &[u8] = include_bytes!("../../../tests/fixtures/images/cmyk.jpg");

    #[test]
    fn cmyk_jpg_to_png_becomes_rgb_without_cmyk_profile() {
        let profile = icc_profile(b"CMYK", 400);
        let jpeg = with_segments(CMYK_JPEG, &icc_segments(&profile));

        let info = png_info(&jpg_png(&jpeg));

        assert_eq!(info.color_type, png::ColorType::Rgb);
        assert!(info.icc_profile.is_none());
    }

    fn segment(marker: u8, payload: &[u8]) -> Vec<u8> {
        let mut out = vec![0xff, marker];
        out.extend_from_slice(&(payload.len() as u16 + 2).to_be_bytes());
        out.extend_from_slice(payload);
        out
    }

    fn date_text(date: &'static str) -> Option<String> {
        let exif = Exif {
            date: Some(date),
            ..Exif::default()
        };
        let jpeg = with_segments(&real_jpeg(8, 8), &[app1(&tiff(&exif))]);
        text_of(&png_info(&jpg_png(&jpeg)), "Creation Time")
    }

    #[test]
    fn malformed_date_time_original_writes_no_creation_time() {
        for date in [
            "2024:5:1 10:20:30",
            "2024 05 01 10 20 30",
            "2024:13:01 10:20:30",
        ] {
            assert_eq!(date_text(date), None, "{date}");
        }
    }

    #[test]
    fn exif_after_fill_bytes_is_copied() {
        let tiff = tiff(&Exif::default());
        let mut filled = vec![0xff];
        filled.extend(app1(&tiff));
        let jpeg = with_segments(&real_jpeg(8, 8), &[filled]);

        let png = jpg_png(&jpeg);

        assert_eq!(png_info(&png).exif_metadata.unwrap().as_ref(), tiff);
    }

    #[test]
    fn incomplete_icc_profile_is_dropped() {
        let profile = icc_profile(b"RGB ", 400);
        let mut segments = icc_segments(&profile);
        segments.remove(0);
        let jpeg = with_segments(&real_jpeg(8, 8), &segments);

        assert!(png_info(&jpg_png(&jpeg)).icc_profile.is_none());
    }

    #[test]
    fn icc_profile_of_other_color_space_is_dropped() {
        let gray = icc_segments(&icc_profile(b"GRAY", 400));
        let jpeg = with_segments(&real_jpeg(8, 8), &gray);

        assert!(png_info(&jpg_png(&jpeg)).icc_profile.is_none());
    }

    #[test]
    fn jpg_to_png_copies_xmp_into_itxt() {
        let xmp = "<x:xmpmeta>Praia</x:xmpmeta>";
        let payload = [b"http://ns.adobe.com/xap/1.0/\0".as_slice(), xmp.as_bytes()].concat();
        let exif = app1(&tiff(&Exif::default()));
        let jpeg = with_segments(&real_jpeg(8, 8), &[segment(0xe1, &payload), exif]);

        let info = png_info(&jpg_png(&jpeg));

        assert_eq!(text_of(&info, "XML:com.adobe.xmp").as_deref(), Some(xmp));
        assert!(info.exif_metadata.is_some());
    }

    #[test]
    fn jpg_beyond_the_decoder_limits_fails_as_too_large() {
        let mut jpeg = real_jpeg(8, 8);
        let sof = jpeg.windows(2).position(|w| w == [0xff, 0xc0]).unwrap();
        jpeg[sof + 5..sof + 9].copy_from_slice(&[0x75, 0x30, 0x75, 0x30]);

        assert_eq!(jpeg_to_png(&jpeg), Err(ImageWriteError::TooLarge));
    }

    #[test]
    fn jpg_to_png_keeps_every_pixel() {
        let jpeg = real_jpeg(16, 12);

        let png = jpeg_to_png(&jpeg).unwrap();

        assert_eq!(
            decoded(&png, ImageFormat::Png),
            decoded(&jpeg, ImageFormat::Jpeg)
        );
    }
}
