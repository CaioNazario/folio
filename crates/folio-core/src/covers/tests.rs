use std::fs::{File, OpenOptions};
use std::io::Cursor;
use std::path::PathBuf;

use image::{ImageFormat, Rgb, RgbImage};
use uuid::Uuid;

mod codecs;
mod endless;
mod fidelity;
mod hostile;

use super::*;
use crate::Error;
use crate::documents::Format;
use crate::epub::test_books::{Book, epub, xhtml};
use crate::images::test_images::{Exif, app1, png as gray_png, tiff, write};
use crate::paths::RelativePath;
use crate::readers::test_pdf::{Writer, pdf_with_page_sizes, pdf_with_password, text};
use crate::size_limit::MAX_DOCUMENT_BYTES;

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const WHITE: [u8; 3] = [255, 255, 255];
/// How far a channel may drift through JPEG.
const TOLERANCE: u8 = 8;

/// A valid, unprotected document in `format`.
fn document(format: Format) -> Document {
    Document {
        id: Uuid::from_u128(1),
        path: RelativePath::from_bytes("doc").unwrap(),
        name: "doc".into(),
        format,
        valid: true,
        protected: false,
        size: 0,
        modified_at: 0,
        created_at: None,
    }
}

/// `bytes` written to a file of its own.
fn file_of(bytes: &[u8]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "doc", bytes);
    (dir, path)
}

fn cover_of_doc(doc: &Document, bytes: &[u8]) -> Option<Vec<u8>> {
    let (_dir, path) = file_of(bytes);
    document_cover(doc, File::open(&path).unwrap(), &path).unwrap()
}

fn cover(format: Format, bytes: &[u8]) -> Option<Vec<u8>> {
    cover_of_doc(&document(format), bytes)
}

fn decoded(jpeg: &[u8]) -> RgbImage {
    image::load_from_memory_with_format(jpeg, ImageFormat::Jpeg)
        .unwrap()
        .to_rgb8()
}

/// The pixel at (`x`, `y`) is `expected`, within [`TOLERANCE`].
#[track_caller]
fn assert_color(image: &RgbImage, (x, y): (u32, u32), expected: [u8; 3]) {
    let found = image.get_pixel(x, y).0;
    let near = found
        .iter()
        .zip(expected)
        .all(|(a, b)| a.abs_diff(b) <= TOLERANCE);
    assert!(near, "at {x},{y}: {found:?}, expected {expected:?}");
}

/// A picture whose left half is `left` and right half is `right`.
fn halves(width: u32, height: u32, left: [u8; 3], right: [u8; 3]) -> RgbImage {
    RgbImage::from_fn(width, height, |x, _| {
        Rgb(if x < width / 2 { left } else { right })
    })
}

fn encoded(image: &RgbImage, format: ImageFormat) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, format).unwrap();
    out.into_inner()
}

/// An EPUB with `metadata` and `items` in its OPF and `image` at
/// `OEBPS/images/capa.bin`.
fn book(metadata: &str, items: &str, image: &[u8]) -> Vec<u8> {
    epub(&Book {
        chapters: vec![xhtml("cap1.xhtml", "Um", "<p>a</p>")],
        metadata,
        items,
        files: vec![("OEBPS/images/capa.bin", image.to_vec())],
        ..Book::default()
    })
}

const COVER_ITEM: &str =
    r#"<item id="capa" href="images/capa.bin" media-type="image/png" properties="cover-image"/>"#;
const PLAIN_ITEM: &str = r#"<item id="capa" href="images/capa.bin" media-type="image/png"/>"#;
const COVER_META: &str = r#"<meta name="cover" content="capa"/>"#;

#[test]
fn epub_3_cover_image_property_gives_the_cover() {
    let png = encoded(&halves(40, 60, RED, BLUE), ImageFormat::Png);

    let jpeg = cover(Format::Epub, &book("", COVER_ITEM, &png)).expect("a cover");

    let image = decoded(&jpeg);
    assert_eq!(image.dimensions(), (40, 60));
    assert_color(&image, (8, 30), RED);
    assert_color(&image, (31, 30), BLUE);
}

#[test]
fn epub_2_cover_meta_gives_the_cover() {
    let png = encoded(&halves(60, 40, BLUE, RED), ImageFormat::Png);

    let jpeg = cover(Format::Epub, &book(COVER_META, PLAIN_ITEM, &png)).expect("a cover");

    let image = decoded(&jpeg);
    assert_eq!(image.dimensions(), (60, 40));
    assert_color(&image, (12, 20), BLUE);
    assert_color(&image, (47, 20), RED);
}

#[test]
fn epub_without_a_declared_cover_has_none() {
    let png = encoded(&halves(40, 60, RED, BLUE), ImageFormat::Png);

    let undeclared = cover(Format::Epub, &book("", PLAIN_ITEM, &png));
    let declared = cover(Format::Epub, &book("", COVER_ITEM, &png));

    assert_eq!(undeclared, None);
    let control = decoded(&declared.expect("the same book, declared"));
    assert_eq!(control.dimensions(), (40, 60));
}

#[test]
fn epub_cover_in_another_image_format_has_none() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>"#;
    let gif = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\xff\x00\x00\x00\x00\x00\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00\x3b";
    let webp = b"RIFF\x1a\x00\x00\x00WEBPVP8L\x0d\x00\x00\x00\x2f\x00\x00\x00\x10\x07\x10\x11\x11\x88\x88\xfe\x07\x00";
    let png = encoded(&halves(4, 4, RED, BLUE), ImageFormat::Png);
    let cover = |image: &[u8]| cover(Format::Epub, &book("", COVER_ITEM, image));

    assert_eq!([cover(svg), cover(gif), cover(webp)], [None, None, None]);
    let control = decoded(&cover(&png).expect("the same book with a PNG"));
    assert_eq!(control.dimensions(), (4, 4));
}

/// A PDF of 612 × 792 pt pages: the first is red above and blue below, the
/// second is all green.
fn two_page_pdf() -> Vec<u8> {
    let first = b"1 0 0 rg 0 396 612 396 re f 0 0 1 rg 0 0 612 396 re f".to_vec();
    let second = b"0 1 0 rg 0 0 612 792 re f".to_vec();
    let mut writer = Writer::default();
    writer.document(&[first, second], "", "<< >>");
    writer.finish()
}

#[test]
fn pdf_cover_is_its_first_page() {
    let jpeg = cover(Format::Pdf, &two_page_pdf()).expect("a cover");

    let image = decoded(&jpeg);
    // 480 wide: 792 × 480.5 ÷ 612 = 621.8 pixels high, truncated.
    assert_eq!(image.dimensions(), (480, 621));
    assert_color(&image, (240, 150), RED);
    assert_color(&image, (240, 470), BLUE);
}

/// `image` as a JPEG whose EXIF says it has to be shown in `orientation`.
fn oriented_jpeg(image: &RgbImage, orientation: u16) -> Vec<u8> {
    let exif = Exif {
        orientation: Some(orientation),
        ..Exif::default()
    };
    let jpeg = encoded(image, ImageFormat::Jpeg);
    [&jpeg[..2], &app1(&tiff(&exif)), &jpeg[2..]].concat()
}

#[test]
fn photo_cover_follows_the_exif_orientation() {
    // Orientation 6 turns the picture 90° clockwise: its left goes up. The
    // turn the other way (8) would put the blue half on top.
    let photo = oriented_jpeg(&halves(64, 32, RED, BLUE), 6);

    let jpeg = cover(Format::Jpeg, &photo).expect("a cover");

    let image = decoded(&jpeg);
    assert_eq!(image.dimensions(), (32, 64));
    assert_color(&image, (16, 8), RED);
    assert_color(&image, (16, 55), BLUE);
}

#[test]
fn a_cover_is_at_most_480_pixels_wide() {
    let png = encoded(&halves(1000, 600, RED, BLUE), ImageFormat::Png);
    // Stored 400 × 960, shown 960 × 400: the width that counts is the shown one.
    let turned = oriented_jpeg(&halves(400, 960, RED, BLUE), 6);

    let from_png = decoded(&cover(Format::Png, &png).expect("a cover"));
    let from_turned = decoded(&cover(Format::Jpeg, &turned).expect("a cover"));

    assert_eq!(from_png.dimensions(), (480, 288));
    assert_color(&from_png, (120, 144), RED);
    assert_color(&from_png, (360, 144), BLUE);
    assert_eq!(from_turned.dimensions(), (480, 200));
    assert_color(&from_turned, (240, 50), RED);
    assert_color(&from_turned, (240, 150), BLUE);
}

#[test]
fn a_small_image_is_not_enlarged() {
    let small = encoded(&halves(40, 20, RED, BLUE), ImageFormat::Png);

    let from_small = decoded(&cover(Format::Png, &small).expect("a cover"));

    assert_eq!(from_small.dimensions(), (40, 20));
    assert_color(&from_small, (8, 10), RED);
    assert_color(&from_small, (31, 10), BLUE);
}

#[test]
fn a_transparent_picture_is_drawn_over_white() {
    // Its right half is transparent black.
    let see_through = image::RgbaImage::from_fn(40, 20, |x, _| {
        image::Rgba(if x < 20 { [255, 0, 0, 255] } else { [0; 4] })
    });
    let mut png = Cursor::new(Vec::new());
    see_through.write_to(&mut png, ImageFormat::Png).unwrap();

    let image = decoded(&cover(Format::Png, &png.into_inner()).expect("a cover"));

    assert_eq!(image.dimensions(), (40, 20));
    assert_color(&image, (8, 10), RED);
    assert_color(&image, (31, 10), WHITE);
}

/// What [`document_cover`] answers for a handle that refuses to be read.
fn unreadable_cover(format: Format) -> std::result::Result<Option<Vec<u8>>, String> {
    let (_dir, path) = file_of(b"content");
    let write_only = OpenOptions::new().write(true).open(&path).unwrap();
    document_cover(&document(format), write_only, &path).map_err(|e| e.to_string())
}

#[test]
fn other_formats_have_no_cover() {
    // The bytes of a picture, so only the format can tell them apart.
    let png = encoded(&halves(4, 4, RED, BLUE), ImageFormat::Png);
    let with_cover = [Format::Pdf, Format::Epub, Format::Jpeg, Format::Png];
    let others = Format::ALL
        .into_iter()
        .filter(|format| !with_cover.contains(format));

    for format in others {
        assert_eq!(cover(format, &png), None, "{format:?}");
        // Not even read: whatever its size or state, there is nothing to draw.
        assert_eq!(unreadable_cover(format), Ok(None), "{format:?}");
    }
    let control = decoded(&cover(Format::Png, &png).expect("the same bytes as a PNG"));
    assert_eq!(control.dimensions(), (4, 4));
}

/// The covers of `bytes` as a protected and as an invalid document.
fn marked(format: Format, bytes: &[u8]) -> [Option<Vec<u8>>; 2] {
    let protected = Document {
        protected: true,
        ..document(format)
    };
    let invalid = Document {
        valid: false,
        ..document(format)
    };
    [protected, invalid].map(|doc| cover_of_doc(&doc, bytes))
}

#[test]
fn protected_and_invalid_documents_have_no_cover() {
    let png = encoded(&halves(4, 4, RED, BLUE), ImageFormat::Png);
    let epub = book("", COVER_ITEM, &png);
    let pdf = two_page_pdf();
    // Told by the index, even over content that would give a cover.
    assert_eq!(marked(Format::Pdf, &pdf), [None, None]);
    assert_eq!(marked(Format::Epub, &epub), [None, None]);
    assert_eq!(marked(Format::Png, &png), [None, None]);
    // Told by the content, when the index does not know yet.
    let locked = pdf_with_password(&[vec![text("a", 72.0, 700.0)]], "user", "owner");
    assert_eq!(cover(Format::Pdf, &locked), None);
    assert_eq!(cover(Format::Pdf, b"%PDF-1.7\ngarbage"), None);
    assert_eq!(cover(Format::Epub, b"PK\x03\x04garbage"), None);
    assert_eq!(cover(Format::Png, &png[..30]), None);
    assert_eq!(cover(Format::Jpeg, b"\xff\xd8\xff\x01garbage"), None);
    let controls = [
        (Format::Pdf, &pdf),
        (Format::Epub, &epub),
        (Format::Png, &png),
    ];
    let drawn = controls.map(|(format, bytes)| cover(format, bytes).is_some());
    assert_eq!(drawn, [true, true, true]);
}

/// What [`document_cover`] answers for `bytes` padded with zeros to `size`.
fn cover_of_size(format: Format, bytes: &[u8], size: u64) -> Option<Vec<u8>> {
    let (_dir, path) = file_of(bytes);
    let writable = OpenOptions::new().write(true).open(&path).unwrap();
    writable.set_len(size).unwrap();
    document_cover(&document(format), File::open(&path).unwrap(), &path).unwrap()
}

#[test]
fn a_file_over_the_limits_has_no_cover() {
    let pdf = two_page_pdf();
    // A real picture, which would be drawn if it were decoded.
    let huge = gray_png(10_001, 10_000);

    let over_size = cover_of_size(Format::Pdf, &pdf, MAX_DOCUMENT_BYTES + 1);
    let at_size = cover_of_size(Format::Pdf, &pdf, pdf.len() as u64);

    assert_eq!(over_size, None);
    assert!(at_size.is_some());
    assert_eq!(cover(Format::Png, &huge), None);
    assert_eq!(cover(Format::Epub, &book("", COVER_ITEM, &huge)), None);
    // So wide that the side limit leaves the page less than one pixel high.
    let sliver = pdf_with_page_sizes(&[(100_000.0, 1.0)]);
    assert_eq!(cover(Format::Pdf, &sliver), None);
}

#[test]
fn a_file_that_cannot_be_opened_is_an_error_not_a_missing_cover() {
    for format in [Format::Pdf, Format::Epub, Format::Jpeg, Format::Png] {
        let (_dir, path) = file_of(b"content");
        // A handle that refuses to be read, as a failing disk would.
        let write_only = OpenOptions::new().write(true).open(&path).unwrap();

        let result = document_cover(&document(format), write_only, &path);

        assert!(
            matches!(&result, Err(Error::Io { path: failed, .. }) if *failed == path),
            "{format:?}: {result:?}"
        );
        // Read and found useless, the same content is just a missing cover.
        assert_eq!(cover(format, b"content"), None, "{format:?}");
    }
}
