use super::*;
use std::borrow::Cow;

use crate::images::read_texts;
use crate::images::test_images::{Exif, tiff};
use crate::writers::image::jpeg_segments::{JpegMetadata, read_metadata, segments};

const SOF0: u8 = 0xc0;
const DQT: u8 = 0xdb;

/// A real RGB PNG of a gradient.
pub(super) fn gradient_png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let pixels: Vec<u8> = (0..height)
        .flat_map(|y| (0..width).flat_map(move |x| [(x * 7) as u8, (y * 5) as u8, (x + y) as u8]))
        .collect();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&pixels).unwrap();
    writer.finish().unwrap();
    out
}

fn payloads(jpeg: &[u8], wanted: u8) -> Vec<Vec<u8>> {
    let found = segments(jpeg).into_iter();
    found
        .filter(|(marker, _)| *marker == wanted)
        .map(|(_, payload)| payload.to_vec())
        .collect()
}

#[test]
fn png_to_jpg_uses_quality_100_and_444_sampling() {
    let jpeg = png_to_jpeg(&gradient_png(16, 16)).unwrap();

    let tables = payloads(&jpeg, DQT);
    assert!(!tables.is_empty());
    for table in tables {
        assert!(table[1..].iter().all(|value| *value == 1), "{table:?}");
    }
    let frame = &payloads(&jpeg, SOF0)[0];
    let components = &frame[6..];
    let factors: Vec<u8> = components.chunks(3).map(|c| c[1]).collect();
    assert_eq!(factors, [0x11, 0x11, 0x11]);
}

/// A PNG of `pixels` (`width` x 1) with the color `color`, 8 bits.
fn png_of(color: png::ColorType, width: u32, pixels: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, 1);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(pixels).unwrap();
    writer.finish().unwrap();
    out
}

fn decoded_rgb(jpeg: &[u8]) -> image::RgbImage {
    let format = image::ImageFormat::Jpeg;
    image::load_from_memory_with_format(jpeg, format)
        .unwrap()
        .to_rgb8()
}

fn near(got: image::Rgb<u8>, want: [u8; 3]) -> bool {
    got.0.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= 3)
}

#[test]
fn png_to_jpg_composites_transparency_over_white() {
    let rgba = [255, 0, 0, 0, 0, 0, 0, 128];
    let png = png_of(png::ColorType::Rgba, 2, &rgba);

    let pixels = decoded_rgb(&png_to_jpeg(&png).unwrap());

    assert!(near(*pixels.get_pixel(0, 0), [255, 255, 255]));
    assert!(near(*pixels.get_pixel(1, 0), [127, 127, 127]));
}

/// A real 8x8 RGB PNG whose header `edit` changes (metadata chunks).
fn png_with(edit: impl FnOnce(&mut png::Info<'static>)) -> Vec<u8> {
    let mut info = png::Info::with_size(8, 8);
    info.color_type = png::ColorType::Rgb;
    info.bit_depth = png::BitDepth::Eight;
    edit(&mut info);
    let mut out = Vec::new();
    let mut writer = png::Encoder::with_info(&mut out, info)
        .unwrap()
        .write_header()
        .unwrap();
    writer.write_image_data(&[90; 8 * 8 * 3]).unwrap();
    writer.finish().unwrap();
    out
}

fn metadata_of(jpeg: &[u8]) -> JpegMetadata {
    read_metadata(jpeg)
}

#[test]
fn png_to_jpg_copies_exif_chunk_into_app1() {
    let exif = Exif {
        make: Some("Canon"),
        orientation: Some(6),
        ..Exif::default()
    };
    let tiff = tiff(&exif);
    let png = png_with(|info| info.exif_metadata = Some(Cow::Owned(tiff.clone())));

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(metadata_of(&jpeg).exif.unwrap(), tiff);
}

/// A fake RGB profile of `len` bytes (only the color space is real).
fn rgb_profile(len: usize) -> Vec<u8> {
    let mut profile: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
    profile[16..20].copy_from_slice(b"RGB ");
    profile
}

#[test]
fn png_to_jpg_copies_icc_profile() {
    for len in [3_000, 150_000] {
        let profile = rgb_profile(len);
        let png = png_with(|info| info.icc_profile = Some(Cow::Owned(profile.clone())));

        let jpeg = png_to_jpeg(&png).unwrap();

        assert_eq!(metadata_of(&jpeg).icc.unwrap(), profile, "{len} bytes");
    }
}

fn text_chunk(info: &mut png::Info<'static>, keyword: &str, text: &str) {
    let chunk = png::text_metadata::TEXtChunk::new(keyword, text);
    info.uncompressed_latin1_text.push(chunk);
}

fn with_texts(info: &mut png::Info<'static>) {
    text_chunk(info, "Title", "Sunset");
    text_chunk(info, "Author", "Ana");
    text_chunk(info, "Creation Time", "2024-05-01T10:20:30");
}

#[test]
fn png_to_jpg_maps_text_chunks_to_exif_fields() {
    let png = png_with(with_texts);

    let jpeg = png_to_jpeg(&png).unwrap();

    let texts = read_texts(&metadata_of(&jpeg).exif.unwrap());
    assert_eq!(texts.title.as_deref(), Some("Sunset"));
    assert_eq!(texts.author.as_deref(), Some("Ana"));
    assert_eq!(texts.created.as_deref(), Some("2024-05-01T10:20:30"));
}

#[test]
fn png_with_exif_keeps_it_unchanged_and_ignores_text_chunks() {
    let exif = Exif {
        make: Some("Canon"),
        ..Exif::default()
    };
    let tiff = tiff(&exif);
    let png = png_with(|info| {
        info.exif_metadata = Some(Cow::Owned(tiff.clone()));
        with_texts(info);
    });

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(metadata_of(&jpeg).exif.unwrap(), tiff);
}

#[test]
fn png_to_jpg_copies_xmp_into_app1() {
    let xmp = "<x:xmpmeta>Sunset</x:xmpmeta>";
    let chunk = png::text_metadata::ITXtChunk::new("XML:com.adobe.xmp", xmp);
    let png = png_with(|info| info.utf8_text.push(chunk));

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(metadata_of(&jpeg).xmp.unwrap(), xmp.as_bytes());
}

#[test]
fn sixteen_bit_png_to_jpg_becomes_eight_bit() {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 2, 1);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Sixteen);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[0x80; 12]).unwrap();
    writer.finish().unwrap();

    let jpeg = png_to_jpeg(&out).unwrap();

    let frame = &payloads(&jpeg, SOF0)[0];
    assert_eq!(frame[0], 8);
    assert!(near(*decoded_rgb(&jpeg).get_pixel(0, 0), [128, 128, 128]));
}

#[test]
fn png_above_100_megapixels_fails_with_image_too_large() {
    let png = crate::images::test_images::png_declaring(10_001, 10_001);

    assert_eq!(png_to_jpeg(&png), Err(ImageWriteError::TooLarge));
}

#[test]
fn corrupt_png_fails_with_read_failed() {
    let result = png_to_jpeg(b"not a png at all");

    assert!(matches!(result, Err(ImageWriteError::Read(_))));
}

#[test]
fn png_wider_than_jpeg_allows_fails_with_image_too_large() {
    let png = crate::images::test_images::png_declaring(70_000, 1_000);

    assert_eq!(png_to_jpeg(&png), Err(ImageWriteError::TooLarge));
}

#[test]
fn icc_profile_too_big_for_jpeg_is_left_out() {
    let mut profile = rgb_profile(255 * 65_519 + 1);
    let metadata = PngMetadata {
        icc: Some(std::mem::take(&mut profile)),
        ..PngMetadata::default()
    };

    assert!(matching_profile(&metadata, Rgb8).is_none());
}

#[test]
fn icc_profile_of_other_color_space_is_left_out() {
    let mut gray = rgb_profile(3_000);
    gray[16..20].copy_from_slice(b"GRAY");
    let png = png_with(|info| info.icc_profile = Some(Cow::Owned(gray)));

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(metadata_of(&jpeg).icc, None);
}

fn only_texts(entries: &[(&str, &str)]) -> Vec<u8> {
    png_with(|info| {
        for (keyword, text) in entries {
            text_chunk(info, keyword, text);
        }
    })
}

#[test]
fn malformed_creation_time_writes_no_date() {
    let png = only_texts(&[
        ("Title", "Sunset"),
        ("Creation Time", "2024-13-45T99:99:99"),
    ]);

    let jpeg = png_to_jpeg(&png).unwrap();

    let tiff = metadata_of(&jpeg).exif.unwrap();
    let exif = exif::Reader::new().read_raw(tiff).unwrap();
    assert!(
        exif.get_field(exif::Tag::ImageDescription, exif::In::PRIMARY)
            .is_some()
    );
    assert!(
        exif.get_field(exif::Tag::DateTimeOriginal, exif::In::PRIMARY)
            .is_none()
    );
}

#[test]
fn empty_text_chunks_write_no_exif_field() {
    let png = only_texts(&[("Title", "  "), ("Author", "")]);

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(metadata_of(&jpeg).exif, None);
}

#[test]
fn xmp_comes_after_exif_app1() {
    let tiff = tiff(&Exif::default());
    let xmp = png::text_metadata::ITXtChunk::new("XML:com.adobe.xmp", "<x/>");
    let png = png_with(|info| {
        info.exif_metadata = Some(Cow::Owned(tiff.clone()));
        info.utf8_text.push(xmp);
    });

    let jpeg = png_to_jpeg(&png).unwrap();

    let app1 = payloads(&jpeg, 0xe1);
    assert!(
        app1[0].starts_with(b"Exif\0\0"),
        "the EXIF is the first APP1"
    );
    assert!(app1[1].starts_with(b"http://ns.adobe.com/xap/1.0/\0"));
}

#[test]
fn grayscale_png_to_jpg_stays_grayscale() {
    let png = png_of(png::ColorType::Grayscale, 2, &[10, 200]);

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(payloads(&jpeg, SOF0)[0][5], 1, "one component");
}

#[test]
fn gray_alpha_png_composites_over_white_as_gray() {
    let png = png_of(png::ColorType::GrayscaleAlpha, 2, &[0, 0, 0, 128]);

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(payloads(&jpeg, SOF0)[0][5], 1, "one component");
    let pixels = decoded_rgb(&jpeg);
    assert!(near(*pixels.get_pixel(0, 0), [255, 255, 255]));
    assert!(near(*pixels.get_pixel(1, 0), [127, 127, 127]));
}

#[test]
fn exif_too_big_for_app1_is_left_out() {
    let png = png_with(|info| info.exif_metadata = Some(Cow::Owned(vec![7; 65_528])));

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(metadata_of(&jpeg).exif, None);
}

#[test]
fn xmp_too_big_for_app1_is_left_out() {
    let text = "x".repeat(65_534);
    let chunk = png::text_metadata::ITXtChunk::new("XML:com.adobe.xmp", text);
    let png = png_with(|info| info.utf8_text.push(chunk));

    let jpeg = png_to_jpeg(&png).unwrap();

    assert_eq!(metadata_of(&jpeg).xmp, None);
    assert!(!jpeg.windows(16).any(|window| window == [b'x'; 16]));
}
