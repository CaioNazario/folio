//! Test-only helpers: pages with text and line drawings, read as a book.

use crate::model::{Block, Inline};
use crate::readers::pdf::test_pdf::{Text, Writer, content, text};
use crate::readers::pdf::{read_pdf, read_pdf_book};

/// A line of prose as wide as the column, its baseline at `y`.
pub fn prose(y: f64) -> Text {
    text(
        "Aos dez dias do mes de marco reuniu-se a assembleia geral.",
        72.0,
        y,
    )
}

pub const PROSE: &str = "Aos dez dias do mes de marco reuniu-se a assembleia geral.";

pub const CAPTION: &str = "Figure 1.1: the flow";

/// The content that shows `texts`.
pub fn shown(texts: &[Text]) -> Vec<u8> {
    content(texts)
}

/// The content that runs the drawing `operators`.
pub fn drawn(operators: &str) -> Vec<u8> {
    format!("{operators}\n").into_bytes()
}

/// Two slanted lines from (100, 500) up to (150, 600) and down to (200,
/// 500), from the bottom left of the page.
pub fn roof() -> Vec<u8> {
    drawn("100 500 m 150 600 l 200 500 l S")
}

/// A PDF of one page whose content is `parts`, in order.
pub fn page_of(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.document(&[parts.concat()], "", "<< >>");
    writer.finish()
}

/// The blocks of the book read from `pdf`.
pub fn book(pdf: &[u8]) -> Vec<Block> {
    let book = read_pdf_book(pdf, None, &mut |_, _| true).unwrap();
    book.model.blocks
}

/// What each block is: the text of a paragraph, or "image".
pub fn outline(blocks: &[Block]) -> Vec<String> {
    blocks.iter().map(sketch).collect()
}

fn sketch(block: &Block) -> String {
    match block {
        Block::Paragraph(inlines) => inlines.iter().map(plain).collect(),
        Block::Image { mime, .. } => mime.clone(),
        other => format!("{other:?}"),
    }
}

fn plain(inline: &Inline) -> String {
    match inline {
        Inline::Text(text) => text.clone(),
        other => format!("{other:?}"),
    }
}

/// Prose, [`roof`] with labels at three heights (the last one just below the
/// drawing) and the caption.
pub fn labelled() -> Vec<u8> {
    let labels = [
        text("Load", 125.0, 540.0),
        text("Save", 110.0, 520.0),
        text("Run", 180.0, 520.0),
        text("Store", 130.0, 489.0),
    ];
    let caption = text(CAPTION, 72.0, 450.0);
    page_of(&[
        shown(&[prose(700.0)]),
        roof(),
        shown(&labels),
        shown(&[caption]),
    ])
}

/// The alternative text of each image.
pub fn alts(blocks: &[Block]) -> Vec<String> {
    let alt = |block: &Block| match block {
        Block::Image { alt, .. } => Some(alt.clone()),
        _ => None,
    };
    blocks.iter().filter_map(alt).collect()
}

/// The size and samples of the only image of `blocks`, a PNG.
pub fn only_png(blocks: &[Block]) -> (u32, u32, Vec<u8>) {
    let images: Vec<&Vec<u8>> = blocks.iter().filter_map(bytes_of).collect();
    assert_eq!(images.len(), 1);
    let decoder = png::Decoder::new(std::io::Cursor::new(images[0]));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut pixels).unwrap();
    (frame.width, frame.height, pixels)
}

pub fn bytes_of(block: &Block) -> Option<&Vec<u8>> {
    match block {
        Block::Image { bytes, .. } => Some(bytes),
        _ => None,
    }
}

/// The blocks of `pdf` as read without looking at what is drawn.
pub fn read(pdf: &[u8]) -> Vec<Block> {
    read_pdf(pdf, None).unwrap().blocks
}

/// Prose, a gray raster image of 200 by 100 points in a level frame, and
/// the caption.
pub fn captioned_picture() -> Vec<u8> {
    let mut writer = Writer::default();
    let dict = "/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8";
    let image = writer.stream(dict, &[0, 85, 170, 255]);
    let parts = [
        shown(&[prose(700.0)]),
        drawn("q 200 0 0 100 100 500 cm /Im1 Do Q"),
        drawn("98 498 204 104 re S"),
        shown(&[text(CAPTION, 72.0, 470.0)]),
    ];
    let resources = format!("/XObject << /Im1 {image} 0 R >>");
    writer.document(&[parts.concat()], &resources, "<< >>");
    writer.finish()
}

/// Prose, [`roof`] and `caption` under it.
pub fn roofed(caption: &str) -> Vec<u8> {
    let caption = text(caption, 72.0, 470.0);
    page_of(&[shown(&[prose(700.0)]), roof(), shown(&[caption])])
}

/// Prose, a gray raster image of 200 by 100 points crossed by a slanted
/// stroke, and the caption.
pub fn crossed_picture() -> Vec<u8> {
    let mut writer = Writer::default();
    let dict = "/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8";
    let image = writer.stream(dict, &[0, 85, 170, 255]);
    let parts = [
        shown(&[prose(700.0)]),
        drawn("q 200 0 0 100 100 500 cm /Im1 Do Q"),
        drawn("110 510 m 290 590 l S"),
        shown(&[text(CAPTION, 72.0, 470.0)]),
    ];
    let resources = format!("/XObject << /Im1 {image} 0 R >>");
    writer.document(&[parts.concat()], &resources, "<< >>");
    writer.finish()
}
