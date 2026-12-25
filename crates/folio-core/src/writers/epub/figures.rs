//! Which blocks of a chapter make one figure: an image and its caption.
//! And the text of the image, shown below the figure.

use super::xhtml::media_type;
use crate::captions::is_caption;
use crate::model::{Block, Inline};
use crate::writers::image_size::image_size;

const METERS_PER_INCH: f64 = 0.0254;
/// An em is a text of 12 points, a sixth of an inch.
const EM_PER_INCH: f64 = 6.0;

/// The blocks of a chapter, numbered, an image and its caption together,
/// unless `apart` says something goes before the second of the two.
pub fn grouped(
    blocks: Vec<Block>,
    apart: impl Fn(usize) -> bool,
) -> impl Iterator<Item = (usize, Vec<Block>)> {
    let mut rest = blocks.into_iter().enumerate().peekable();
    std::iter::from_fn(move || {
        let (index, block) = rest.next()?;
        let partner =
            rest.next_if(|(next_index, next)| !apart(*next_index) && is_pair(&block, next));
        let mut group = vec![block];
        group.extend(partner.map(|(_, next)| next));
        Some((index, group))
    })
}

/// The lines of the text of the image in `blocks`, if it has more than one.
pub fn text_lines(blocks: &[Block]) -> Option<Vec<String>> {
    let alt = blocks.iter().find_map(|block| match block {
        Block::Image { alt, .. } => Some(alt),
        _ => None,
    })?;
    let lines: Vec<String> = alt.lines().map(String::from).collect();
    (lines.len() > 1).then_some(lines)
}

/// What the collapsed text of an image is called in a book in `language`.
pub fn text_label(language: &str) -> &'static str {
    let primary = language.split(['-', '_']).next().unwrap_or_default();
    match primary.to_ascii_lowercase().as_str() {
        "pt" => "Texto da imagem",
        "es" => "Texto de la imagen",
        "fr" => "Texte de l’image",
        "de" => "Text im Bild",
        "it" => "Testo dell’immagine",
        _ => "Text in the image",
    }
}

fn is_pair(first: &Block, second: &Block) -> bool {
    is_shown(first) && is_caption_block(second) || is_caption_block(first) && is_shown(second)
}

/// Whether `block` is an image the book can hold and a caption may name: a
/// formula, which declares its size, is none.
fn is_shown(block: &Block) -> bool {
    matches!(block, Block::Image { mime, bytes, .. }
        if media_type(mime).is_some() && width_em(bytes).is_none())
}

/// The width the image in `bytes` is shown at, in em, when it declares its
/// resolution, as a formula does to be in the size of the text.
pub fn width_em(bytes: &[u8]) -> Option<f64> {
    let (width, _) = image_size(bytes)?;
    let inches = f64::from(width) / (f64::from(per_meter(bytes)?) * METERS_PER_INCH);
    Some(inches * EM_PER_INCH)
}

/// The horizontal pixels per meter of the `pHYs` of a PNG, which comes
/// before the pixels.
fn per_meter(png: &[u8]) -> Option<u32> {
    let mut chunks = png.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    loop {
        let length = u32::from_be_bytes(chunks.get(..4)?.try_into().ok()?);
        let kind = chunks.get(4..8)?;
        if kind == b"IDAT" {
            return None;
        }
        if kind == b"pHYs" {
            return per_meter_of(chunks.get(8..17)?);
        }
        chunks = chunks.get(12 + usize::try_from(length).ok()?..)?;
    }
}

/// The `pHYs` data: x, y and the unit, which is 1 for meters.
fn per_meter_of(data: &[u8]) -> Option<u32> {
    let x = u32::from_be_bytes(data.get(..4)?.try_into().ok()?);
    (data.get(8) == Some(&1) && x > 0).then_some(x)
}

fn is_caption_block(block: &Block) -> bool {
    matches!(block, Block::Paragraph(content) if is_caption(&plain(content)))
}

/// The text of `content`, without its emphasis and links.
fn plain(content: &[Inline]) -> String {
    content.iter().map(plain_inline).collect()
}

fn plain_inline(inline: &Inline) -> String {
    match inline {
        Inline::Text(text) | Inline::Code(text) => text.clone(),
        Inline::Bold(inner) | Inline::Italic(inner) => plain(inner),
        Inline::Link { content, .. } => plain(content),
        Inline::LineBreak => " ".to_string(),
    }
}
