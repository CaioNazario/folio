use exif::experimental::Writer;
use exif::{Field, In, Rational, Tag, Value};
use image::codecs::jpeg::{JpegEncoder, PixelDensity, PixelDensityUnit};
use image::{ExtendedColorType, ImageEncoder};

use super::*;
use crate::images::test_images::{Exif, app1, jpeg, png_declaring, real_jpeg, tiff};
use crate::readers::read_pdf_metadata;
use crate::writers::image::tests::{icc_segments, with_segments};
use crate::writers::pdf::image_probe::{Probe, probe};

/// The pixels of the 8x8 test PNGs: 3 samples of `depth` bytes per pixel.
fn samples(depth: usize) -> Vec<u8> {
    (0..8 * 8 * 3 * depth)
        .map(|i| (i * 7 % 256) as u8)
        .collect()
}

/// An 8x8 RGB PNG; `edit` changes its header (density, texts, profile).
fn png_of(depth: png::BitDepth, edit: impl FnOnce(&mut png::Info<'static>)) -> Vec<u8> {
    let bytes = if depth == png::BitDepth::Sixteen {
        2
    } else {
        1
    };
    let mut info = png::Info::with_size(8, 8);
    info.color_type = png::ColorType::Rgb;
    info.bit_depth = depth;
    edit(&mut info);
    let mut out = Vec::new();
    let encoder = png::Encoder::with_info(&mut out, info).unwrap();
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&samples(bytes)).unwrap();
    writer.finish().unwrap();
    out
}

fn png_with(edit: impl FnOnce(&mut png::Info<'static>)) -> Vec<u8> {
    png_of(png::BitDepth::Eight, edit)
}

fn dims(x: u32, y: u32, unit: png::Unit) -> png::PixelDimensions {
    png::PixelDimensions {
        xppu: x,
        yppu: y,
        unit,
    }
}

fn jpeg_density(width: u32, height: u32, density: PixelDensity) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, 90);
    encoder.set_pixel_density(density);
    let pixels = vec![120; (width * height * 3) as usize];
    let color = ExtendedColorType::Rgb8;
    encoder.write_image(&pixels, width, height, color).unwrap();
    out
}

/// A TIFF whose resolution is `num / denom` in both axes, in inches.
fn resolution_tiff(num: u32, denom: u32) -> Vec<u8> {
    let rational = || Value::Rational(vec![Rational { num, denom }]);
    let fields = [
        (Tag::XResolution, rational()),
        (Tag::YResolution, rational()),
        (Tag::ResolutionUnit, Value::Short(vec![2])),
    ];
    let mut writer = Writer::new();
    let fields: Vec<Field> = fields
        .into_iter()
        .map(|(tag, value)| Field {
            tag,
            ifd_num: In::PRIMARY,
            value,
        })
        .collect();
    fields.iter().for_each(|field| writer.push_field(field));
    let mut out = std::io::Cursor::new(Vec::new());
    writer.write(&mut out, false).unwrap();
    out.into_inner()
}

/// An sRGB profile of version 4.2, the newest krilla puts in a PDF.
fn srgb_profile() -> Vec<u8> {
    let mut profile = moxcms::ColorProfile::new_srgb().encode().unwrap();
    profile[9] = 0x20;
    profile
}

fn oriented_jpeg(orientation: u16) -> Vec<u8> {
    let exif = Exif {
        orientation: Some(orientation),
        ..Exif::default()
    };
    with_segments(&real_jpeg(40, 20), &[app1(&tiff(&exif))])
}

fn page_of(jpeg: &[u8]) -> Probe {
    probe(&jpeg_to_pdf(jpeg.to_vec()).unwrap())
}

fn assert_close(actual: (f64, f64), expected: (f64, f64)) {
    let close = |a: f64, b: f64| (a - b).abs() < 0.2;
    assert!(
        close(actual.0, expected.0) && close(actual.1, expected.1),
        "{actual:?} is not {expected:?}"
    );
}

fn assert_exact(actual: (f64, f64), expected: (f64, f64)) {
    assert_eq!(actual, expected);
}

#[test]
fn jpg_to_pdf_embeds_jpeg_bytes_unchanged() {
    let jpeg = real_jpeg(40, 20);
    let images = page_of(&jpeg).images;
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].filters, "[DctDecode]");
    assert_eq!(images[0].raw, jpeg);
}

#[test]
fn png_to_pdf_embeds_pixels_losslessly() {
    let png = png_with(|_| {});
    let images = probe(&png_to_pdf(png).unwrap()).images;
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].decoded.as_deref(), Some(samples(1).as_slice()));
}

#[test]
fn sixteen_bit_png_to_pdf_keeps_sixteen_bits_and_profile() {
    let profile = srgb_profile();
    let png = png_of(png::BitDepth::Sixteen, |info| {
        info.icc_profile = Some(profile.into());
    });
    let image = &probe(&png_to_pdf(png).unwrap()).images[0];
    assert_eq!(image.bits_per_component, Some(16));
    assert_eq!(image.decoded.as_deref(), Some(samples(2).as_slice()));
    assert!(image.has_icc_profile);
}

#[test]
fn pdf_page_size_follows_declared_density() {
    let from_jfif = page_of(&jpeg_density(300, 150, PixelDensity::dpi(150)));
    assert_exact(from_jfif.media_box, (144.0, 72.0));
    let wide = page_of(&jpeg_density(4000, 10, PixelDensity::dpi(72)));
    assert_exact(wide.media_box, (4000.0, 10.0));
    let png = png_with(|info| info.pixel_dims = Some(dims(5906, 5906, png::Unit::Meter)));
    assert_close(probe(&png_to_pdf(png).unwrap()).media_box, (3.84, 3.84));
}

#[test]
fn pdf_page_size_without_density_is_72_dpi() {
    assert_close(page_of(&real_jpeg(40, 20)).media_box, (40.0, 20.0));
    let png = probe(&png_to_pdf(png_with(|_| {})).unwrap());
    assert_close(png.media_box, (8.0, 8.0));
}

#[test]
fn invalid_density_falls_back_to_72_dpi() {
    let infinite = with_segments(&real_jpeg(40, 20), &[app1(&resolution_tiff(1, 0))]);
    assert_close(page_of(&infinite).media_box, (40.0, 20.0));
    let zero = png_with(|info| info.pixel_dims = Some(dims(0, 0, png::Unit::Meter)));
    assert_close(probe(&png_to_pdf(zero).unwrap()).media_box, (8.0, 8.0));
}

#[test]
fn page_larger_than_pdf_limit_is_scaled_down() {
    let page = page_of(&jpeg_density(16_000, 800, PixelDensity::dpi(72)));
    assert_close(page.media_box, (14_400.0, 720.0));
}

#[test]
fn unitless_density_keeps_pixel_aspect_ratio() {
    let ratio = PixelDensity {
        density: (1, 2),
        unit: PixelDensityUnit::PixelAspectRatio,
    };
    assert_close(
        page_of(&jpeg_density(40, 20, ratio)).media_box,
        (80.0, 20.0),
    );
    let png = png_with(|info| info.pixel_dims = Some(dims(1, 2, png::Unit::Unspecified)));
    assert_close(probe(&png_to_pdf(png).unwrap()).media_box, (16.0, 8.0));
}

#[test]
fn pdf_page_is_rotated_by_exif_orientation() {
    let jpeg = oriented_jpeg(6);
    let page = page_of(&jpeg);
    assert_eq!((page.media_box, page.rotation), ((20.0, 40.0), 0));
    assert_eq!(page.images[0].raw, jpeg);
    let [a, _, _, d, ..] = page.images[0].transform;
    assert!(a.abs() < 1e-6 && d.abs() < 1e-6, "{a} {d}");
}

#[test]
fn mirrored_orientation_is_applied_without_resampling() {
    let upright = page_of(&oriented_jpeg(1)).images[0].transform;
    let mirrored = page_of(&oriented_jpeg(2));
    let [a, b, c, d, ..] = mirrored.images[0].transform;
    assert_eq!(mirrored.images[0].raw, oriented_jpeg(2));
    assert_close((a, d), (-upright[0], upright[3]));
    assert!(b.abs() < 1e-6 && c.abs() < 1e-6);
    let turned = page_of(&oriented_jpeg(6)).images[0].transform;
    let transposed = page_of(&oriented_jpeg(5));
    assert_eq!(transposed.media_box, (20.0, 40.0));
    let [a, b, c, d, ..] = transposed.images[0].transform;
    assert!(a.abs() < 1e-6 && d.abs() < 1e-6);
    assert_close((b, c), (turned[1], -turned[2]));
}

#[test]
fn png_exif_orientation_rotates_the_page() {
    let exif = Exif {
        orientation: Some(6),
        ..Exif::default()
    };
    let png = png_with(|info| info.exif_metadata = Some(tiff(&exif).into()));
    let page = probe(&png_to_pdf(png).unwrap());
    let size = (page.media_box.0 as u32, page.media_box.1 as u32);
    assert_eq!(size, (8, 8));
    let wide = png_declaring_wide(&exif);
    assert_close(probe(&png_to_pdf(wide).unwrap()).media_box, (4.0, 8.0));
}

/// A 8x4 PNG with the EXIF `exif`.
fn png_declaring_wide(exif: &Exif) -> Vec<u8> {
    let mut info = png::Info::with_size(8, 4);
    info.color_type = png::ColorType::Rgb;
    info.bit_depth = png::BitDepth::Eight;
    info.exif_metadata = Some(tiff(exif).into());
    let mut out = Vec::new();
    let mut writer = png::Encoder::with_info(&mut out, info)
        .unwrap()
        .write_header()
        .unwrap();
    writer.write_image_data(&[7; 8 * 4 * 3]).unwrap();
    writer.finish().unwrap();
    out
}

#[test]
fn image_to_pdf_maps_title_author_and_date() {
    let exif = Exif {
        description: Some("Praia"),
        artist: Some("Ana Souza"),
        date: Some("2024:05:01 10:20:30"),
        ..Exif::default()
    };
    let jpeg = with_segments(&real_jpeg(8, 8), &[app1(&tiff(&exif))]);
    let metadata = read_pdf_metadata(&jpeg_to_pdf(jpeg).unwrap()).unwrap();
    assert_eq!(metadata.title.as_deref(), Some("Praia"));
    assert_eq!(metadata.author.as_deref(), Some("Ana Souza"));
    assert_eq!(metadata.created_at, Some(1_714_558_830_000));
}

#[test]
fn image_to_pdf_keeps_icc_profile() {
    let profile = srgb_profile();
    let jpeg = with_segments(&real_jpeg(8, 8), &icc_segments(&profile));
    assert!(page_of(&jpeg).images[0].has_icc_profile);
    let png = png_with(|info| info.icc_profile = Some(profile.clone().into()));
    assert!(probe(&png_to_pdf(png).unwrap()).images[0].has_icc_profile);
}

#[test]
fn image_above_100_megapixels_to_pdf_fails_with_image_too_large() {
    let png = png_declaring(20_000, 6_000);
    assert_eq!(png_to_pdf(png), Err(ImageWriteError::TooLarge));
}

#[test]
fn corrupt_png_to_pdf_fails_with_read_failed() {
    let result = png_to_pdf(b"\x89PNG\r\n\x1a\nnot a png".to_vec());
    assert!(matches!(result, Err(ImageWriteError::Read(_))));
}

#[test]
fn truncated_png_to_pdf_fails_with_read_failed() {
    let mut png = png_with(|_| {});
    png.truncate(png.len() - 30);
    assert!(matches!(png_to_pdf(png), Err(ImageWriteError::Read(_))));
}

#[test]
fn jpg_with_corrupt_scan_enters_as_it_is() {
    let mut jpeg = real_jpeg(40, 20);
    let end = jpeg.len() - 4;
    jpeg[end - 20..end].fill(0x55);
    assert_eq!(page_of(&jpeg).images[0].raw, jpeg);
}

#[test]
fn page_side_is_never_below_three_points() {
    let strip = image_facts(
        &jpeg_density(1, 16_000, PixelDensity::dpi(72)),
        Format::Jpeg,
    )
    .unwrap();
    assert_eq!(strip.points, (3.0, 14_400.0));
    let ratio = png_with(|info| info.pixel_dims = Some(dims(65_535, 1, png::Unit::Unspecified)));
    let flat = image_facts(&ratio, Format::Png).unwrap();
    assert_eq!(flat.points, (3.0, 8.0));
}

#[test]
fn jpg_wider_than_16384_to_pdf_fails_with_image_too_large() {
    let wide = jpeg(20_000, 4_000, None);
    assert_eq!(jpeg_to_pdf(wide), Err(ImageWriteError::TooLarge));
}

#[test]
fn png_chunk_above_krilla_limit_to_pdf_fails_with_image_too_large() {
    let png = png_with(|info| {
        let text = "a".repeat(65 << 20);
        let chunk = png::text_metadata::TEXtChunk::new("Comment", text);
        info.uncompressed_latin1_text.push(chunk);
    });
    assert_eq!(png_to_pdf(png), Err(ImageWriteError::TooLarge));
}

#[test]
fn icc_profile_newer_than_4_2_is_left_out() {
    let mut profile = srgb_profile();
    profile[9] = 0x30;
    let png = png_with(|info| info.icc_profile = Some(profile.into()));
    assert!(!probe(&png_to_pdf(png).unwrap()).images[0].has_icc_profile);
}
