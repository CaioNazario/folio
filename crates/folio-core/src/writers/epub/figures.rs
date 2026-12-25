//! Which blocks of a chapter make one figure: an image and its caption.
//! And the text of the image, shown below the figure.

use super::xhtml::media_type;
use crate::captions::is_caption;
use crate::model::{Block, Inline};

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

/// Whether `block` is an image the book can hold.
fn is_shown(block: &Block) -> bool {
    matches!(block, Block::Image { mime, .. } if media_type(mime).is_some())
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
