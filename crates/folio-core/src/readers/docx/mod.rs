//! The DOCX reader: WordprocessingML parts translated into the document
//! model (spec 07, "Leitores").

mod body;
mod break_count;
mod context;
mod images;
mod inlines;
mod lists;
mod metadata;
mod numbering;
mod package;
mod page_breaks;
mod rels;
mod styles;
mod tables;
#[cfg(test)]
pub(crate) mod test_docx;
mod xml;

use super::check_inflated;
use super::office_protection::package_bytes;
use context::Context;
pub(crate) use inlines::merge as merge_inlines;
pub(crate) use lists::{Item, Numbered, Piece, group as group_lists};
pub(crate) use metadata::core_metadata;
pub use metadata::read_docx_metadata;
pub(crate) use metadata::read_docx_paged_metadata;
use metadata::{metadata_of, pages_of};
pub(crate) use package::Package;
pub(crate) use xml::{Element, MAX_PACKAGE_NODES, Node, parse_with_entities};

use super::ReadError;
use crate::model::{Block, DocumentModel};
use crate::size_limit::MAX_DOCUMENT_BYTES;

/// The document model of a DOCX file; `password` opens a protected one.
pub fn read_docx(bytes: &[u8], password: Option<&str>) -> Result<DocumentModel, ReadError> {
    read_docx_within(bytes, password, MAX_DOCUMENT_BYTES)
}

/// [`read_docx`], refusing a package whose parts inflate past `limit` bytes.
fn read_docx_within(
    bytes: &[u8],
    password: Option<&str>,
    limit: u64,
) -> Result<DocumentModel, ReadError> {
    read_docx_capped(bytes, password, limit, MAX_LONG_PART_NODES)
}

/// The most nodes of each of the two parts a long or old document makes
/// large: `word/document.xml`, its text, and `word/numbering.xml`, where Word
/// piles up list definitions. Set for a peak of about 1 GB, measured in
/// release on the body: the worst shape found (chains of elements with one
/// child, plus text) peaks at 945 MiB here, and at 975 MiB with `numbering.xml`
/// and `core.xml` at their limits too. A 1009-page DOCX from LibreOffice has
/// 418,686 nodes, and a heavily formatted synthetic one of a thousand pages
/// about 1.15 million.
const MAX_LONG_PART_NODES: usize = 2_400_000;

/// [`read_docx_within`], refusing a `document.xml` or a `numbering.xml` of
/// more than `max_long_part_nodes` nodes.
fn read_docx_capped(
    bytes: &[u8],
    password: Option<&str>,
    limit: u64,
    max_long_part_nodes: usize,
) -> Result<DocumentModel, ReadError> {
    let bytes = package_bytes(bytes, password)?;
    check_inflated(&bytes, limit)?;
    let mut package = Package::open(&bytes)?;
    // The other parts first: their trees are gone before the body's is built.
    let context = Context::of(&mut package, max_long_part_nodes)?;
    let (blocks, pages) = body_of(&mut package, &context, max_long_part_nodes)?;
    Ok(DocumentModel {
        metadata: metadata_of(&mut package, pages, MAX_PACKAGE_NODES)?.0,
        blocks,
        ..DocumentModel::default()
    })
}

/// The blocks of `document.xml` and the pages its breaks make. The tree ends
/// here, before the property parts become trees of their own.
fn body_of(
    package: &mut Package,
    context: &Context,
    max_nodes: usize,
) -> Result<(Vec<Block>, u32), ReadError> {
    let document = package.xml_within("word/document.xml", max_nodes)?;
    // A document without a body is empty, not broken.
    let blocks = document
        .child("body")
        .map(|body| body::blocks_of(body, context));
    Ok((blocks.unwrap_or_default(), pages_of(&document)))
}

#[cfg(test)]
mod tests {
    use super::test_docx::{self, NAMESPACES, docx, docx_with, styles, zip_of};
    use super::*;
    use crate::model::Inline;

    fn blocks(body: &str) -> Vec<Block> {
        read_docx(&docx(body), None).unwrap().blocks
    }

    fn para(text: &str) -> Block {
        Block::Paragraph(vec![Inline::Text(text.to_string())])
    }

    #[test]
    fn read_docx_maps_plain_paragraphs() {
        let body = concat!(
            "<w:p><w:r><w:t>Primeiro.</w:t></w:r></w:p>",
            "<w:p><w:r><w:t xml:space=\"preserve\">Segundo </w:t></w:r>",
            "<w:r><w:t>parágrafo.</w:t></w:r></w:p>",
        );

        assert_eq!(
            blocks(body),
            [para("Primeiro."), para("Segundo parágrafo.")]
        );
    }

    fn heading(level: u8, text: &str) -> Block {
        Block::Heading {
            level,
            content: vec![Inline::Text(text.to_string())],
        }
    }

    /// A paragraph with the style `id` holding `text`.
    fn styled(id: &str, text: &str) -> String {
        format!(r#"<w:p><w:pPr><w:pStyle w:val="{id}"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#)
    }

    #[test]
    fn read_docx_maps_heading_styles_by_name_with_levels() {
        // Word in Portuguese names the style ids after the translated name.
        let styles = styles(concat!(
            r#"<w:style w:type="paragraph" w:styleId="Ttulo1"><w:name w:val="heading 1"/></w:style>"#,
            r#"<w:style w:type="paragraph" w:styleId="Ttulo3"><w:name w:val="heading 3"/></w:style>"#,
        ));
        let body = styled("Ttulo1", "Um") + &styled("Ttulo3", "Três");

        let model = read_docx(
            &docx_with(&body, &[("word/styles.xml", styles.as_bytes())]),
            None,
        )
        .unwrap();

        assert_eq!(model.blocks, [heading(1, "Um"), heading(3, "Três")]);
    }

    #[test]
    fn read_docx_maps_page_break_to_page_break_block() {
        let body = concat!(
            "<w:p><w:r><w:t>Capa</w:t><w:br w:type=\"page\"/></w:r>",
            "<w:r><w:t>Corpo</w:t></w:r></w:p>",
        );

        assert_eq!(
            blocks(body),
            [para("Capa"), Block::PageBreak, para("Corpo")]
        );
    }

    #[test]
    fn read_docx_skips_empty_paragraphs() {
        let body = concat!(
            "<w:p/><w:p><w:r><w:t>Capa</w:t></w:r></w:p>",
            "<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>",
            "<w:p><w:r><w:rPr><w:b/></w:rPr></w:r><w:r><w:t>Corpo</w:t></w:r></w:p>",
        );

        assert_eq!(
            blocks(body),
            [para("Capa"), Block::PageBreak, para("Corpo")]
        );
    }

    #[test]
    fn read_docx_maps_quote_style_to_quote() {
        let styles = styles(concat!(
            r#"<w:style w:type="paragraph" w:styleId="Citao"><w:name w:val="Quote"/></w:style>"#,
            r#"<w:style w:type="paragraph" w:styleId="CitaoIntensa"><w:name w:val="Intense Quote"/></w:style>"#,
        ));
        let body = styled("Citao", "Ser ou não ser")
            + &styled("CitaoIntensa", "eis a questão")
            + &styled("Normal", "Fim.");

        let model = read_docx(
            &docx_with(&body, &[("word/styles.xml", styles.as_bytes())]),
            None,
        )
        .unwrap();

        let quote = Block::Quote(vec![para("Ser ou não ser"), para("eis a questão")]);
        assert_eq!(model.blocks, [quote, para("Fim.")]);
    }

    #[test]
    fn read_docx_of_document_without_body_has_no_blocks() {
        let document = format!("<w:document {NAMESPACES}/>");

        let model =
            read_docx(&zip_of(&[("word/document.xml", document.as_bytes())]), None).unwrap();

        assert_eq!(model.blocks, []);
    }

    fn failure(bytes: &[u8]) -> ReadError {
        read_docx(bytes, None).unwrap_err()
    }

    #[test]
    fn read_docx_refuses_package_that_inflates_past_limit() {
        let zeros = vec![0u8; 1024 * 1024];
        let bomb = docx_with("", &[("word/media/zeros.bin", zeros.as_slice())]);
        let limit = 64 * 1024;

        let result = read_docx_within(&bomb, None, limit);

        assert!(matches!(result, Err(ReadError::Failed(_))));
    }

    #[test]
    fn docx_within_limit_still_opens() {
        let bytes = docx("<w:p><w:r><w:t>Cabe</w:t></w:r></w:p>");
        let inflated = (1..)
            .find(|limit| check_inflated(&bytes, *limit).is_ok())
            .unwrap();

        let model = read_docx_within(&bytes, None, inflated).unwrap();

        assert_eq!(model.blocks, vec![para("Cabe")]);
    }

    #[test]
    fn docx_nested_past_max_depth_is_invalid() {
        let body = format!("{}{}", "<w:p>".repeat(300_000), "</w:p>".repeat(300_000));

        assert_eq!(
            failure(&docx(&body)),
            ReadError::Failed("nested too deep".to_string())
        );
    }

    #[test]
    fn read_docx_fails_with_read_failed_on_broken_zip() {
        assert!(matches!(
            failure(b"PK\x03\x04 quebrado"),
            ReadError::Failed(_)
        ));
    }

    #[test]
    fn read_docx_fails_with_read_failed_on_missing_document_xml() {
        let zip = zip_of(&[("word/styles.xml", b"<w:styles/>".as_slice())]);

        assert_eq!(
            failure(&zip),
            ReadError::Failed("missing part word/document.xml".to_string())
        );
    }

    #[test]
    fn read_docx_fails_with_read_failed_on_malformed_xml() {
        let zip = zip_of(&[(
            "word/document.xml",
            b"<w:document><w:body></w:document>".as_slice(),
        )]);

        assert!(matches!(failure(&zip), ReadError::Failed(_)));
    }

    /// A DOCX at a `document.xml` limit of 100 nodes, then one past it and
    /// one past the limit in each of the other parts.
    fn books_around_the_node_limits() -> [Vec<u8>; 7] {
        // The document, its five namespaces, the body and the paragraph
        // take 11 nodes: 89 empty elements reach the injected 100.
        let body = |filler| {
            let paragraph = "<w:p><w:r><w:t>Cabe</w:t></w:r></w:p>";
            docx(&(paragraph.to_string() + &"<a/>".repeat(filler)))
        };
        let huge = format!("<a>{}</a>", "<a/>".repeat(MAX_PACKAGE_NODES));
        let with_huge = |name| docx_with("", &[(name, huge.as_bytes())]);
        // `numbering.xml` follows the injected limit, as the body does.
        let long = format!("<a>{}</a>", "<a/>".repeat(100));
        [
            body(89),
            body(90),
            with_huge("word/styles.xml"),
            docx_with("", &[("word/numbering.xml", long.as_bytes())]),
            with_huge(test_docx::RELS),
            with_huge("docProps/core.xml"),
            with_huge("docProps/app.xml"),
        ]
    }

    #[test]
    fn converting_a_docx_with_too_many_elements_is_refused() {
        let books = books_around_the_node_limits();

        let read = books.map(|bytes| {
            let model = read_docx_capped(&bytes, None, MAX_DOCUMENT_BYTES, 100);
            model.map(|model| model.blocks)
        });

        let refused = || Err(ReadError::Failed("too many XML nodes".into()));
        let kept = Ok(vec![para("Cabe")]);
        let mut expected = vec![kept];
        expected.resize_with(7, refused);
        assert_eq!(read.to_vec(), expected);
    }

    /// A DOCX of uncompressed parts: deflating megabytes in a debug build
    /// would take longer than reading them.
    fn stored_docx(body: &str, parts: &[(&str, &str)]) -> Vec<u8> {
        let document = format!("<w:document {NAMESPACES}><w:body>{body}</w:body></w:document>");
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, content) in [("word/document.xml", document.as_str())]
            .iter()
            .chain(parts)
        {
            zip.start_file(*name, stored).unwrap();
            std::io::Write::write_all(&mut zip, content.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn a_docx_of_a_thousand_pages_is_still_converted() {
        // 27 paragraphs of 43 nodes a page, with the attributes Word writes:
        // 1.16 million nodes, past the limit of the other parts.
        let run = concat!(
            r#"<w:r w:rsidR="1"><w:rPr><w:rFonts w:ascii="A" w:hAnsi="A" w:cs="A"/>"#,
            r#"<w:b/><w:sz w:val="24"/></w:rPr><w:t>palavra </w:t></w:r>"#,
        );
        let paragraph = format!(
            r#"<w:p w:rsidR="1" w:rsidP="2" w:rsidRDefault="3"><w:pPr><w:jc w:val="both"/></w:pPr>{}</w:p>"#,
            run.repeat(3)
        );

        let body = paragraph.repeat(27_000);

        let model = read_docx(&stored_docx(&body, &[]), None).unwrap();

        assert_eq!(model.blocks.len(), 27_000);
    }

    /// A `numbering.xml` of `count` definitions of nine numbered levels, each
    /// with its list: list `n` points to definition `n`.
    fn list_definitions(count: u32) -> String {
        let level = concat!(
            r#"<w:lvl w:ilvl="0" w:tplc="1" w:tentative="1"><w:start w:val="1"/>"#,
            r#"<w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/><w:lvlJc w:val="left"/>"#,
            r#"<w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr>"#,
            r#"<w:rPr><w:rFonts w:ascii="S" w:hAnsi="S" w:hint="default"/></w:rPr></w:lvl>"#,
        );
        let levels = level.repeat(9);
        let definitions: String = (1..=count)
            .map(|n| {
                format!(r#"<w:abstractNum w:abstractNumId="{n}">{levels}</w:abstractNum>"#)
                    + &format!(r#"<w:num w:numId="{n}"><w:abstractNumId w:val="{n}"/></w:num>"#)
            })
            .collect();
        format!("<w:numbering {NAMESPACES}>{definitions}</w:numbering>")
    }

    #[test]
    fn a_docx_with_thousands_of_list_definitions_is_still_converted() {
        // 195 nodes a definition: 1.07 million.
        let numbering = list_definitions(5_500);
        let body = test_docx::list_item(5_500, 0, "Um");
        let parts = [("word/numbering.xml", numbering.as_str())];

        let model = read_docx(&stored_docx(&body, &parts), None).unwrap();

        let list = Block::List {
            ordered: true,
            items: vec![vec![para("Um")]],
        };
        assert_eq!(model.blocks, [list]);
    }
}
