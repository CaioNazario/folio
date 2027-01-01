//! The pictures of `draw:frame` in the body as visual blocks (spec 16).

use super::super::{Element, ReadError};
use super::frames::{self, Media, Part};
use super::page_geometry::signed_length;
use super::styles::Styles;
use super::visual_blocks::{Place, VisualBlock, paragraph};

/// A picture of the body, with the size its frame gives it, in points.
#[derive(Debug, PartialEq)]
pub struct VisualImage {
    pub bytes: Vec<u8>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub alt: String,
}

/// The picture of a frame, unless the semantic reader leaves it out.
pub(super) fn image_block(frame: &Element, media: &Media) -> Option<VisualBlock> {
    let picture = frames::picture_of(frame, media)?;
    let size = |name: &str| frame.attribute(name).and_then(signed_length);
    Some(VisualBlock::Image(VisualImage {
        bytes: picture.bytes,
        width: size("width").filter(|width| *width > 0.0),
        height: size("height").filter(|height| *height > 0.0),
        alt: picture.alt,
    }))
}

/// A paragraph, cut in two where a frame stands in the middle of it.
pub(super) fn paragraph_parts(
    element: &Element,
    styles: &Styles,
    place: Place,
) -> Result<Vec<VisualBlock>, ReadError> {
    if !frames::contains_frame(element) {
        return Ok(vec![paragraph(element, styles, place)]);
    }
    let parts = frames::split(element, place.copies)?;
    let last = parts.len() - 1;
    let mut blocks = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        match part {
            Part::Content(piece) => {
                let ends = (index == 0, index == last);
                blocks.extend(piece_block(piece, styles, place, ends));
            }
            Part::Frame(frame) => blocks.extend(image_block(frame, place.media)),
        }
    }
    Ok(blocks)
}

/// A piece of a cut paragraph: only the first keeps the break before and
/// only the last the break after; a blank piece without a break is dropped.
fn piece_block(
    piece: &Element,
    styles: &Styles,
    place: Place,
    (first, last): (bool, bool),
) -> Option<VisualBlock> {
    let mut block = paragraph(piece, styles, place);
    if let VisualBlock::Paragraph(text) = &mut block {
        text.page_breaks = (text.page_breaks.0 && first, text.page_breaks.1 && last);
        let blank = text.runs.is_empty() && text.page_breaks == (false, false);
        return (!blank).then_some(block);
    }
    Some(block)
}

/// A heading, with the pictures of the frames it holds right after it.
pub(super) fn heading_parts(element: &Element, styles: &Styles, place: Place) -> Vec<VisualBlock> {
    let mut blocks = vec![paragraph(element, styles, place)];
    let frames = frames::frames_in(element);
    blocks.extend(
        frames
            .into_iter()
            .filter_map(|frame| image_block(frame, place.media)),
    );
    blocks
}

#[cfg(test)]
mod tests {
    use super::super::VisualBlock;
    use crate::readers::{read_odt_paged_source, test_odt::odt_with};

    pub(super) const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x01\0\0\0\x01";

    pub(super) fn frame(href: &str, attributes: &str) -> String {
        format!(
            r#"<draw:frame {attributes}><draw:image xlink:href="{href}"/><svg:desc>Logo</svg:desc></draw:frame>"#
        )
    }

    fn blocks_of(body: &str) -> Vec<VisualBlock> {
        let odt = odt_with(body, "", &[("Pictures/a.png", PNG)]);
        read_odt_paged_source(&odt).unwrap().blocks
    }

    #[test]
    fn frame_becomes_a_visual_image_block() {
        let body = format!(
            "<text:p>antes</text:p>{}<text:p>depois</text:p>",
            frame("Pictures/a.png", "")
        );

        let blocks = blocks_of(&body);

        let [
            VisualBlock::Paragraph(_),
            VisualBlock::Image(image),
            VisualBlock::Paragraph(_),
        ] = blocks.as_slice()
        else {
            panic!("paragraph, image, paragraph; got {blocks:?}");
        };
        assert_eq!(image.bytes, PNG);
        assert_eq!(image.alt, "Logo");
    }

    fn text_of(paragraph: &super::super::VisualParagraph) -> String {
        let text = |run: &super::super::VisualRun| match &run.content {
            super::super::VisualContent::Text(text) => text.clone(),
            _ => String::new(),
        };
        paragraph.runs.iter().map(text).collect()
    }

    fn texts(blocks: &[VisualBlock]) -> Vec<String> {
        blocks
            .iter()
            .map(|block| match block {
                VisualBlock::Paragraph(p) => text_of(p),
                VisualBlock::Image(_) => "<image>".into(),
                other => panic!("unexpected {other:?}"),
            })
            .collect()
    }

    #[test]
    fn frame_in_the_middle_of_a_paragraph_splits_it() {
        let body = format!(
            "<text:p>Antes{}Depois</text:p>",
            frame("Pictures/a.png", "")
        );

        assert_eq!(texts(&blocks_of(&body)), ["Antes", "<image>", "Depois"]);
    }

    #[test]
    fn linked_and_unknown_body_images_are_skipped() {
        let body = [
            frame("http://example.com/a.png", ""),
            frame("file:///tmp/a.png", ""),
            frame("Pictures/a.emf", ""),
        ]
        .concat();
        let odt = odt_with(&body, "", &[("Pictures/a.emf", b"EMF")]);

        let blocks = read_odt_paged_source(&odt).unwrap().blocks;

        assert!(blocks.is_empty(), "{blocks:?}");
    }
}
