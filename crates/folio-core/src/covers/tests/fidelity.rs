//! What a cover keeps of its picture: depth, color, orientation and size.

use super::*;

/// A 4 × 4 PNG repeating `pixel`.
fn flat_png(color: png::ColorType, depth: png::BitDepth, pixel: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 4, 4);
    encoder.set_color(color);
    encoder.set_depth(depth);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&pixel.repeat(16)).unwrap();
    writer.finish().unwrap();
    out
}

#[test]
fn a_sixteen_bit_picture_gives_the_same_cover_as_the_eight_bit_one() {
    use png::BitDepth::{Eight, Sixteen};
    use png::ColorType::{Grayscale, GrayscaleAlpha, Rgb, Rgba};
    // Each 16-bit sample is its 8-bit one in the high byte, which is what the
    // conversion keeps; 0x80FF would round up to 129.
    let pairs: [(png::ColorType, &[u8]); 4] = [
        (Grayscale, &[0x80]),
        (GrayscaleAlpha, &[0x80, 0xc0]),
        (Rgb, &[0x80, 0x40, 0x20]),
        (Rgba, &[0x80, 0x40, 0x20, 0xc0]),
    ];

    for (color, eight) in pairs {
        let sixteen: Vec<u8> = eight.iter().flat_map(|sample| [*sample, 0xff]).collect();
        let narrow = cover(Format::Png, &flat_png(color, Eight, eight)).expect("a cover");
        let wide = cover(Format::Png, &flat_png(color, Sixteen, &sixteen)).expect("a cover");

        assert_eq!(decoded(&wide), decoded(&narrow), "{color:?}");
    }
    let gray = cover(Format::Png, &flat_png(Grayscale, Sixteen, &[0x80, 0xff]));
    assert_color(&decoded(&gray.unwrap()), (2, 2), [128, 128, 128]);
}

/// The first eight entries, in file order, of the first quantization table of
/// `jpeg`: the luminance one.
fn luma_quantizers(jpeg: &[u8]) -> Vec<u8> {
    let marker = jpeg.windows(2).position(|pair| pair == [0xff, 0xdb]);
    // The marker, the length and the table's id come first.
    let start = marker.expect("a quantization table") + 5;
    jpeg[start..start + 8].to_vec()
}

#[test]
fn a_cover_is_saved_at_quality_85() {
    let png = encoded(&halves(40, 60, RED, BLUE), ImageFormat::Png);
    let covers = [
        cover(Format::Png, &png),
        cover(Format::Epub, &book("", COVER_ITEM, &png)),
        cover(Format::Pdf, &two_page_pdf()),
    ];

    // The standard table (16, 11, 12, 14, 12, 10, 16, 14) scaled to 30 %,
    // which is quality 85.
    for jpeg in covers {
        assert_eq!(
            luma_quantizers(&jpeg.expect("a cover")),
            [5, 3, 4, 4, 4, 3, 5, 4]
        );
    }
}

/// A picture whose top half is `top` and bottom half is `bottom`.
fn stacked(width: u32, height: u32, top: [u8; 3], bottom: [u8; 3]) -> RgbImage {
    RgbImage::from_fn(width, height, |_, y| {
        Rgb(if y < height / 2 { top } else { bottom })
    })
}

/// A one-page PDF drawing `content`, with `boxes` for its page boxes.
fn pdf_in_boxes(content: &[u8], boxes: &str) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.document(&[content.to_vec()], "", "<< >>");
    let mut objects = writer.objects.iter_mut();
    let page = objects
        .find(|object| object.starts_with(b"<< /Type /Page "))
        .expect("the page");
    let text = String::from_utf8(page.clone()).unwrap();
    *page = text.replace("/MediaBox [0 0 612 792]", boxes).into_bytes();
    writer.finish()
}

/// A one-page PDF of 100 × 2000 pt, red above and blue below.
fn tall_pdf() -> Vec<u8> {
    let content = b"1 0 0 rg 0 1000 100 1000 re f 0 0 1 rg 0 0 100 1000 re f".to_vec();
    pdf_in_boxes(&content, "/MediaBox [0 0 100 2000]")
}

#[test]
fn a_very_tall_page_or_picture_fits_in_the_height() {
    let picture = stacked(100, 2000, RED, BLUE);
    let covers = [
        cover(Format::Pdf, &tall_pdf()),
        cover(Format::Png, &encoded(&picture, ImageFormat::Png)),
        // Stored on its side: the height that counts is the shown one.
        cover(
            Format::Jpeg,
            &oriented_jpeg(&halves(2000, 100, RED, BLUE), 6),
        ),
    ];

    for jpeg in covers {
        let image = decoded(&jpeg.expect("a cover"));
        // Whole, not cut: 2000 to 1440 takes 100 to 72.
        assert_eq!(image.dimensions(), (72, 1440));
        assert_color(&image, (36, 10), RED);
        assert_color(&image, (36, 1429), BLUE);
    }
}

/// An ICC profile of `size` bytes for the color space `space`, as far as a
/// cover reads one.
fn profile(space: &[u8; 4], size: usize) -> Vec<u8> {
    let mut bytes = vec![7; size];
    bytes[16..20].copy_from_slice(space);
    bytes
}

/// A picture encoded as `format` with the ICC profile `icc`.
fn with_profile(format: ImageFormat, icc: &[u8]) -> Vec<u8> {
    use image::ImageEncoder;
    use image::codecs::{jpeg::JpegEncoder, png::PngEncoder};

    let picture = halves(8, 8, RED, BLUE);
    let color = image::ExtendedColorType::Rgb8;
    let mut out = Vec::new();
    if format == ImageFormat::Png {
        let mut encoder = PngEncoder::new(&mut out);
        encoder.set_icc_profile(icc.to_vec()).unwrap();
        encoder.write_image(&picture, 8, 8, color).unwrap();
        return out;
    }
    let mut encoder = JpegEncoder::new(&mut out);
    encoder.set_icc_profile(icc.to_vec()).unwrap();
    encoder.write_image(&picture, 8, 8, color).unwrap();
    out
}

fn profile_of(jpeg: &[u8]) -> Option<Vec<u8>> {
    use image::ImageDecoder;
    let mut decoder = image::codecs::jpeg::JpegDecoder::new(Cursor::new(jpeg)).unwrap();
    decoder.icc_profile().unwrap()
}

/// The profile of the cover of a picture in `format` with the profile `icc`.
fn kept(format: ImageFormat, icc: &[u8]) -> Option<Vec<u8>> {
    let kind = match format {
        ImageFormat::Png => Format::Png,
        _ => Format::Jpeg,
    };
    profile_of(&cover(kind, &with_profile(format, icc)).expect("a cover"))
}

#[test]
fn a_cover_keeps_the_color_profile() {
    let rgb = profile(b"RGB ", 600);

    for format in [ImageFormat::Png, ImageFormat::Jpeg] {
        assert_eq!(kept(format, &rgb), Some(rgb.clone()), "{format:?}");
        // Not for the RGB pixels a cover has.
        assert_eq!(kept(format, &profile(b"CMYK", 600)), None, "{format:?}");
        assert_eq!(kept(format, &profile(b"GRAY", 600)), None, "{format:?}");
        // Too large to keep one per document.
        assert_eq!(
            kept(format, &profile(b"RGB ", (1 << 20) + 1)),
            None,
            "{format:?}"
        );
        let largest = profile(b"RGB ", 1 << 20);
        assert_eq!(kept(format, &largest), Some(largest.clone()), "{format:?}");
    }
}

/// A JPEG of `image` whose Exif gives the orientation as a `LONG`.
fn long_oriented_jpeg(image: &RgbImage, orientation: u32) -> Vec<u8> {
    let mut tiff = b"II*\0\x08\0\0\0\x01\0".to_vec();
    tiff.extend(0x0112_u16.to_le_bytes());
    tiff.extend(4_u16.to_le_bytes());
    tiff.extend(1_u32.to_le_bytes());
    tiff.extend(orientation.to_le_bytes());
    tiff.extend(0_u32.to_le_bytes());
    let jpeg = encoded(image, ImageFormat::Jpeg);
    [&jpeg[..2], &app1(&tiff), &jpeg[2..]].concat()
}

#[test]
fn the_cover_is_turned_as_the_properties_say() {
    let photo = long_oriented_jpeg(&halves(64, 32, RED, BLUE), 6);
    let (_dir, path) = file_of(&photo);
    let shown = crate::images::displayed_size(&path, Format::Jpeg).unwrap();

    let image = decoded(&cover(Format::Jpeg, &photo).expect("a cover"));

    assert_eq!(shown, Some((32, 64)));
    assert_eq!(image.dimensions(), (32, 64));
    assert_color(&image, (16, 8), RED);
    assert_color(&image, (16, 55), BLUE);
}

#[test]
fn a_page_with_an_empty_crop_box_has_no_cover() {
    let content = b"1 0 0 rg 0 0 612 792 re f".to_vec();
    let with_crop = |crop: &str| {
        let boxes = format!("/MediaBox [0 0 612 792] /CropBox [{crop}]");
        cover(Format::Pdf, &pdf_in_boxes(&content, &boxes))
    };

    // Nothing of the page is inside them: it would be drawn all white.
    let empty = ["0 0 0 0", "100 100 100 500", "1000 1000 1200 1200"].map(with_crop);
    let cropped = decoded(&with_crop("0 0 306 792").expect("a cover"));

    assert_eq!(empty, [None, None, None]);
    // 306 × 792 pt at 480.5 pixels wide is 1243.6 high, truncated.
    assert_eq!(cropped.dimensions(), (480, 1243));
    assert_color(&cropped, (240, 620), RED);
}
