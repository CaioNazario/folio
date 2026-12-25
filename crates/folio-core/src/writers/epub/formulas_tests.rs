//! Tests of the formulas of a written EPUB.

use std::io::{Cursor, Read};

use png::{BitDepth, ColorType, Encoder, PixelDimensions, Unit};

use super::tests::{book, chapter, paragraph, written};
use crate::model::Block;

/// A white PNG of 200 by 10 pixels that declares `per_meter`, when given.
fn png(per_meter: Option<u32>) -> Block {
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, 200, 10);
    encoder.set_color(ColorType::Grayscale);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_pixel_dims(per_meter.map(|per_meter| PixelDimensions {
        xppu: per_meter,
        yppu: per_meter,
        unit: Unit::Meter,
    }));
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[255; 2000]).unwrap();
    writer.finish().unwrap();
    Block::Image {
        bytes,
        mime: "image/png".to_string(),
        alt: "x = 1".to_string(),
    }
}

/// The XHTML of the only chapter of a book of `blocks`.
fn page_of(blocks: Vec<Block>) -> String {
    let bytes = written(book(vec![chapter("Um", blocks)]));
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xhtml = String::new();
    let mut entry = archive.by_name("EPUB/chapter-001.xhtml").unwrap();
    entry.read_to_string(&mut xhtml).unwrap();
    xhtml
}

#[test]
fn write_epub_shows_a_formula_in_the_size_of_the_text() {
    // 200 pixels at 200 dpi are an inch: 6 em of 12 points.
    let page = page_of(vec![png(Some(7874))]);

    let img = r#"<img src="images/image-001.png" alt="x = 1" style="width: 6.0em"/>"#;
    assert!(page.contains(img), "{page}");
}

#[test]
fn write_epub_keeps_the_size_of_an_image_that_declares_no_resolution() {
    let page = page_of(vec![png(None)]);

    let img = r#"<img src="images/image-001.png" alt="x = 1"/>"#;
    assert!(page.contains(img), "{page}");
}

#[test]
fn write_epub_does_not_take_the_caption_of_a_figure_for_a_formula() {
    let page = page_of(vec![png(Some(7874)), paragraph("Figure 1: the flow")]);

    assert!(!page.contains("<figcaption>"), "{page}");
    assert!(page.contains("<p>Figure 1: the flow</p>"), "{page}");
}
