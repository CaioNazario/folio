//! The Markdown reader: comrak's tree translated into the document model,
//! and the YAML front matter into metadata (spec 07, "Leitores").

mod blocks;
mod date;
mod depth;
mod front_matter;
mod inlines;
mod yaml_json;
mod yaml_limits;
mod yaml_scalar;

use comrak::nodes::{AstNode, NodeValue};
use comrak::{Arena, Options, parse_document};
use front_matter::metadata_of;
use inlines::Images;
pub(crate) use inlines::plain_text;

use super::decode_text;
use crate::model::{DocumentModel, Metadata};

/// What the image at an address of the document is, as whoever reads the
/// Markdown resolves it: the reader itself never touches the disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageLookup {
    /// An image file to embed.
    Found { bytes: Vec<u8>, mime: String },
    /// A web image, never downloaded: it becomes a link with the alt text.
    Remote,
    /// Missing, outside the workspace, too large or not an image: the alt
    /// text stays.
    Unavailable,
}

/// [`read_md`], with each image address resolved by `images`.
pub fn read_md_with(bytes: &[u8], images: &mut dyn FnMut(&str) -> ImageLookup) -> DocumentModel {
    let text = decode_text(bytes);
    let arena = Arena::new();
    let root = parse_document(&arena, &text, &options());
    depth::cap_depth(root);
    DocumentModel {
        metadata: front_matter_of(root).map_or_else(Metadata::default, |yaml| metadata_of(&yaml)),
        blocks: blocks::blocks_of(root, &Images::new(images)),
        ..DocumentModel::default()
    }
}

/// The document model of a Markdown file; images become their alt text.
pub fn read_md(bytes: &[u8]) -> DocumentModel {
    read_md_with(bytes, &mut |_| ImageLookup::Unavailable)
}

/// The raw front matter block, when the document starts with one.
fn front_matter_of<'a>(root: &'a AstNode<'a>) -> Option<String> {
    let first = root.first_child()?;
    match &first.data().value {
        NodeValue::FrontMatter(raw) => Some(raw.clone()),
        _ => None,
    }
}

/// The GitHub extensions the model can represent, and YAML front matter
/// between `---` lines.
pub(crate) fn options() -> Options<'static> {
    let mut options = Options::default();
    options.extension.front_matter_delimiter = Some("---".to_string());
    options.extension.tasklist = true;
    options.extension.table = true;
    options.extension.strikethrough = true;
    options
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Block, Inline};

    fn blocks(markdown: &str) -> Vec<Block> {
        read_md(markdown.as_bytes()).blocks
    }

    fn text(text: &str) -> Inline {
        Inline::Text(text.to_string())
    }

    #[test]
    fn read_md_maps_headings_with_levels() {
        assert_eq!(
            blocks("# Um\n\n### Três\n"),
            [
                Block::Heading {
                    level: 1,
                    content: vec![text("Um")]
                },
                Block::Heading {
                    level: 3,
                    content: vec![text("Três")]
                },
            ]
        );
    }

    #[test]
    fn read_md_maps_bold_italic_and_inline_code() {
        assert_eq!(
            blocks("Um **forte** e _leve_ com `código`.\n"),
            [Block::Paragraph(vec![
                text("Um "),
                Inline::Bold(vec![text("forte")]),
                text(" e "),
                Inline::Italic(vec![text("leve")]),
                text(" com "),
                Inline::Code("código".to_string()),
                text("."),
            ])]
        );
    }

    #[test]
    fn read_md_maps_links() {
        assert_eq!(
            blocks("Veja [as **notas**](../Notas.md).\n"),
            [Block::Paragraph(vec![
                text("Veja "),
                Inline::Link {
                    target: "../Notas.md".to_string(),
                    content: vec![text("as "), Inline::Bold(vec![text("notas")])],
                },
                text("."),
            ])]
        );
    }

    #[test]
    fn read_md_maps_soft_break_to_space_and_hard_break_to_line_break() {
        assert_eq!(
            blocks("um\ndois  \ntrês\n"),
            [Block::Paragraph(vec![
                text("um"),
                text(" "),
                text("dois"),
                Inline::LineBreak,
                text("três"),
            ])]
        );
    }

    fn para(content: &str) -> Block {
        Block::Paragraph(vec![text(content)])
    }

    #[test]
    fn read_md_maps_nested_ordered_and_unordered_lists() {
        assert_eq!(
            blocks("1. Um\n   - A\n   - B\n2. Dois\n"),
            [Block::List {
                ordered: true,
                items: vec![
                    vec![
                        para("Um"),
                        Block::List {
                            ordered: false,
                            items: vec![vec![para("A")], vec![para("B")]],
                        },
                    ],
                    vec![para("Dois")],
                ],
            }]
        );
    }

    #[test]
    fn read_md_maps_task_list_items_to_list_items() {
        assert_eq!(
            blocks("- [ ] fazer\n- [x] feito\n"),
            [Block::List {
                ordered: false,
                items: vec![vec![para("fazer")], vec![para("feito")]],
            }]
        );
    }

    #[test]
    fn read_md_maps_block_quote() {
        assert_eq!(
            blocks("> Citado\n>\n> Segundo\n"),
            [Block::Quote(vec![para("Citado"), para("Segundo")])]
        );
    }

    #[test]
    fn read_md_maps_code_block_with_language() {
        assert_eq!(
            blocks("```rust title=x\nfn main() {}\n```\n\n    indentado\n"),
            [
                Block::Code {
                    language: Some("rust".to_string()),
                    text: "fn main() {}\n".to_string(),
                },
                Block::Code {
                    language: None,
                    text: "indentado\n".to_string(),
                },
            ]
        );
    }

    #[test]
    fn read_md_maps_table() {
        assert_eq!(
            blocks("| Nome | Nota |\n|---|---:|\n| Ana | **10** |\n"),
            [Block::Table {
                rows: vec![
                    vec![vec![text("Nome")], vec![text("Nota")]],
                    vec![vec![text("Ana")], vec![Inline::Bold(vec![text("10")])]],
                ],
            }]
        );
    }

    #[test]
    fn read_md_maps_thematic_break_to_separator() {
        assert_eq!(
            blocks("Antes\n\n***\n\nDepois\n"),
            [para("Antes"), Block::Separator, para("Depois")]
        );
    }

    #[test]
    fn read_md_keeps_text_of_strikethrough() {
        assert_eq!(
            blocks("um ~~riscado~~ fim\n"),
            [Block::Paragraph(vec![
                text("um "),
                text("riscado"),
                text(" fim")
            ])]
        );
    }

    #[test]
    fn read_md_drops_html_tags_keeping_text() {
        assert_eq!(
            blocks("<div>\nbloco cru\n</div>\n\nUm <b>forte</b>.\n"),
            [Block::Paragraph(vec![
                text("Um "),
                text("forte"),
                text(".")
            ])]
        );
    }

    #[test]
    fn read_md_without_resolver_maps_image_to_alt_text() {
        assert_eq!(
            blocks("Veja ![o gráfico](g.png) aqui\n"),
            [Block::Paragraph(vec![
                text("Veja "),
                text("o gráfico"),
                text(" aqui")
            ])]
        );
    }

    #[test]
    fn read_md_separates_yaml_front_matter_from_body() {
        assert_eq!(
            blocks("---\ntitle: Notas\n---\n\n# Corpo\n"),
            [Block::Heading {
                level: 1,
                content: vec![text("Corpo")]
            }]
        );
    }

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

    /// Reads `markdown` finding every image except `remota.png`, a web one.
    fn blocks_with_images(markdown: &str) -> Vec<Block> {
        let mut images = |url: &str| match url {
            "https://exemplo.org/remota.png" => ImageLookup::Remote,
            "sumiu.png" => ImageLookup::Unavailable,
            _ => ImageLookup::Found {
                bytes: PNG.to_vec(),
                mime: "image/png".to_string(),
            },
        };
        read_md_with(markdown.as_bytes(), &mut images).blocks
    }

    fn image(alt: &str) -> Block {
        Block::Image {
            bytes: PNG.to_vec(),
            mime: "image/png".to_string(),
            alt: alt.to_string(),
        }
    }

    #[test]
    fn read_md_with_turns_found_image_alone_in_paragraph_into_image_block() {
        assert_eq!(
            blocks_with_images("![o gráfico](g.png)\n"),
            [image("o gráfico")]
        );
    }

    #[test]
    fn read_md_with_splits_paragraph_around_found_image() {
        assert_eq!(
            blocks_with_images("Antes ![g](g.png) depois\n"),
            [
                Block::Paragraph(vec![text("Antes ")]),
                image("g"),
                Block::Paragraph(vec![text(" depois")]),
            ]
        );
    }

    #[test]
    fn read_md_with_turns_remote_image_into_link_with_alt_text() {
        let link = Inline::Link {
            target: "https://exemplo.org/remota.png".to_string(),
            content: vec![text("logo")],
        };

        assert_eq!(
            blocks_with_images("![logo](https://exemplo.org/remota.png)\n"),
            [Block::Paragraph(vec![link])]
        );
    }

    #[test]
    fn read_md_with_keeps_alt_text_of_unavailable_image() {
        assert_eq!(
            blocks_with_images("Veja ![sumiu](sumiu.png)\n"),
            [Block::Paragraph(vec![text("Veja "), text("sumiu")])]
        );
    }

    /// `pairs` bold spans around one letter, each inside the previous one.
    fn nested_bold(pairs: usize) -> String {
        format!("{}x{}\n", "**a ".repeat(pairs), " a**".repeat(pairs))
    }

    fn bold_levels(inlines: &[Inline]) -> usize {
        let levels = inlines.iter().map(|inline| match inline {
            Inline::Bold(content) => 1 + bold_levels(content),
            _ => 0,
        });
        levels.max().unwrap_or(0)
    }

    /// The bold levels and the text of a document of a single paragraph.
    fn levels_and_text(markdown: &str) -> (usize, String) {
        match blocks(markdown).as_slice() {
            [Block::Paragraph(inlines)] => (bold_levels(inlines), plain_text(inlines)),
            other => panic!("expected one paragraph, got {} blocks", other.len()),
        }
    }

    #[test]
    fn emphasis_nested_past_the_limit_becomes_plain_text() {
        let pairs = depth::MAX_DEPTH + 36;
        let text = format!("{}x{}", "a ".repeat(pairs), " a".repeat(pairs));
        assert_eq!(
            levels_and_text(&nested_bold(pairs)),
            (depth::MAX_DEPTH, text)
        );
    }

    #[test]
    fn emphasis_nested_within_the_limit_is_kept() {
        let pairs = depth::MAX_DEPTH;
        let text = format!("{}x{}", "a ".repeat(pairs), " a".repeat(pairs));
        assert_eq!(levels_and_text(&nested_bold(pairs)), (pairs, text));
    }

    /// `block` inside `quotes` quotes.
    fn quoted(quotes: usize, block: Block) -> Block {
        (0..quotes).fold(block, |inner, _| Block::Quote(vec![inner]))
    }

    fn paragraph(content: &str) -> Block {
        Block::Paragraph(vec![text(content)])
    }

    #[test]
    fn quote_nested_past_the_limit_becomes_plain_text() {
        let markdown = format!("{}a\n", "> ".repeat(depth::MAX_DEPTH + 36));
        assert_eq!(
            blocks(&markdown),
            [quoted(depth::MAX_DEPTH, paragraph("a"))]
        );
    }

    #[test]
    fn list_nested_past_the_limit_becomes_plain_text() {
        // comrak stops lists at 50 levels: only inside quotes do they pass the limit.
        let quotes = depth::MAX_DEPTH - 1;
        let prefix = "> ".repeat(quotes);
        let markdown = format!("{prefix}- a\n{prefix}  - b\n");
        let list = Block::List {
            ordered: false,
            items: vec![vec![paragraph("a"), paragraph("b")]],
        };
        assert_eq!(blocks(&markdown), [quoted(quotes, list)]);
    }

    #[test]
    fn a_markdown_nested_thousands_of_levels_deep_is_read() {
        // Run on the 2 MB of a test thread: a recursive walk would overflow it.
        let levels = 20_000;
        let text = format!("{}x{}", "a ".repeat(levels), " a".repeat(levels));
        assert_eq!(
            levels_and_text(&nested_bold(levels)),
            (depth::MAX_DEPTH, text)
        );
        let quotes = format!("{}a\n", "> ".repeat(levels));
        assert_eq!(blocks(&quotes), [quoted(depth::MAX_DEPTH, paragraph("a"))]);
    }

    /// The blocks of `marked` inside `quotes` quotes, with every image found.
    fn read_quoted(quotes: usize, marked: &str) -> Vec<Block> {
        blocks_with_images(&format!("{}{marked}\n", "> ".repeat(quotes)))
    }

    /// `content` as the only paragraph inside `quotes` quotes.
    fn plain_quoted(quotes: usize, content: &str) -> [Block; 1] {
        [quoted(quotes, paragraph(content))]
    }

    #[test]
    fn italic_past_the_limit_becomes_plain_text() {
        let full = depth::MAX_DEPTH;
        assert_eq!(read_quoted(full, "*a*"), plain_quoted(full, "a"));
    }

    #[test]
    fn strikethrough_counts_as_a_level() {
        // It takes the last level, which leaves none to the bold.
        let below = depth::MAX_DEPTH - 1;
        assert_eq!(read_quoted(below, "~~**a**~~"), plain_quoted(below, "a"));
    }

    #[test]
    fn image_past_the_limit_becomes_its_alt_text() {
        let full = depth::MAX_DEPTH;
        assert_eq!(read_quoted(full, "![alt](u)"), plain_quoted(full, "alt"));
    }

    #[test]
    fn link_past_the_limit_becomes_its_text() {
        let full = depth::MAX_DEPTH;
        assert_eq!(read_quoted(full, "[a](u)"), plain_quoted(full, "a"));
    }
}
