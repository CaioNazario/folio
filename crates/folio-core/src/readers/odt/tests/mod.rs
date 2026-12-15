mod rework;

use super::test_odt::{meta_xml, odt, odt_styled, odt_with, styles_xml};
use super::{read_odt, read_odt_metadata, read_odt_within};
use crate::model::{Block, Inline, Metadata};
use crate::readers::{ReadError, test_docx::zip_of};

/// The blocks of the ODT whose body is `body`.
fn blocks(body: &str) -> Vec<Block> {
    read_odt(&odt(body)).unwrap().blocks
}

fn text(text: &str) -> Inline {
    Inline::Text(text.to_string())
}

fn para(content: &str) -> Block {
    Block::Paragraph(vec![text(content)])
}

#[test]
fn read_odt_maps_plain_paragraphs() {
    let body = "<text:p>Primeiro.</text:p><text:p>Segundo parágrafo.</text:p>";

    assert_eq!(
        blocks(body),
        [para("Primeiro."), para("Segundo parágrafo.")]
    );
}

#[test]
fn empty_paragraphs_are_dropped() {
    let body = "<text:p/><text:p>Fica.</text:p><text:p>  </text:p><text:p></text:p>";

    assert_eq!(blocks(body), [para("Fica.")]);
}

#[test]
fn odt_without_text_is_an_empty_document() {
    let bytes = odt("");

    assert_eq!(read_odt(&bytes).unwrap().blocks, []);
}

fn heading(level: u8, content: &str) -> Block {
    Block::Heading {
        level,
        content: vec![text(content)],
    }
}

#[test]
fn text_h_becomes_heading_of_its_outline_level() {
    let body = r#"<text:h text:outline-level="2">Seção</text:h><text:p>Corpo.</text:p>"#;

    assert_eq!(blocks(body), [heading(2, "Seção"), para("Corpo.")]);
}

#[test]
fn heading_without_outline_level_is_level_one() {
    assert_eq!(blocks("<text:h>Título</text:h>"), [heading(1, "Título")]);
}

#[test]
fn heading_above_level_six_is_level_six() {
    let body = r#"<text:h text:outline-level="9">Fundo</text:h>"#;

    assert_eq!(blocks(body), [heading(6, "Fundo")]);
}

#[test]
fn list_header_heading_is_a_heading() {
    let body = r#"<text:list><text:list-header><text:h text:is-list-header="true">Lista</text:h></text:list-header></text:list>"#;

    assert_eq!(blocks(body), [heading(1, "Lista")]);
}

#[test]
fn xml_whitespace_collapses_to_one_space() {
    let body = "<text:p>  Um   dois\n\t  três </text:p>";

    assert_eq!(blocks(body), [para("Um dois três ")]);
}

#[test]
fn text_s_inserts_c_spaces_capped_at_a_thousand() {
    let body = r#"<text:p>a<text:s/>b</text:p><text:p>a<text:s text:c="3"/>b</text:p><text:p>a<text:s text:c="5000"/>b</text:p>"#;

    let expected = [
        para("a b"),
        para("a   b"),
        para(&format!("a{}b", " ".repeat(1000))),
    ];
    assert_eq!(blocks(body), expected);
}

#[test]
fn text_tab_becomes_one_space() {
    assert_eq!(blocks("<text:p>a<text:tab/>b</text:p>"), [para("a b")]);
}

#[test]
fn line_break_becomes_a_line_break() {
    let body = "<text:p>a<text:line-break/>b</text:p>";

    let expected = Block::Paragraph(vec![text("a"), Inline::LineBreak, text("b")]);
    assert_eq!(blocks(body), [expected]);
}

/// The blocks of the ODT with the `automatic` styles and the `body`.
fn blocks_styled(automatic: &str, body: &str) -> Vec<Block> {
    read_odt(&odt_styled(automatic, body)).unwrap().blocks
}

/// A text style `name` with the `properties` of `style:text-properties`.
fn text_style(name: &str, properties: &str) -> String {
    format!(
        r#"<style:style style:name="{name}" style:family="text"><style:text-properties {properties}/></style:style>"#
    )
}

fn bold(content: &str) -> Inline {
    Inline::Bold(vec![text(content)])
}

fn italic(content: &str) -> Inline {
    Inline::Italic(vec![text(content)])
}

fn span(style: &str, content: &str) -> String {
    format!(r#"<text:span text:style-name="{style}">{content}</text:span>"#)
}

#[test]
fn bold_and_italic_spans_become_emphasis() {
    let styles = text_style("T1", r#"fo:font-weight="bold""#)
        + &text_style("T2", r#"fo:font-style="italic""#);
    let body = format!("<text:p>a {} {}</text:p>", span("T1", "b"), span("T2", "c"));

    let expected = Block::Paragraph(vec![text("a "), bold("b"), text(" "), italic("c")]);
    assert_eq!(blocks_styled(&styles, &body), [expected]);
}

#[test]
fn numeric_font_weight_from_600_is_bold() {
    let styles = text_style("T1", r#"fo:font-weight="600""#)
        + &text_style("T2", r#"fo:font-weight="900""#)
        + &text_style("T3", r#"fo:font-weight="500""#);
    let body = format!(
        "<text:p>{}{}{}</text:p>",
        span("T1", "a"),
        span("T3", "b"),
        span("T2", "c")
    );

    let expected = Block::Paragraph(vec![bold("a"), text("b"), bold("c")]);
    assert_eq!(blocks_styled(&styles, &body), [expected]);
}

#[test]
fn oblique_font_style_is_italic() {
    let styles = text_style("T1", r#"fo:font-style="oblique""#);
    let body = format!("<text:p>{}</text:p>", span("T1", "a"));

    assert_eq!(
        blocks_styled(&styles, &body),
        [Block::Paragraph(vec![italic("a")])]
    );
}

#[test]
fn paragraph_style_emphasis_applies_to_its_text() {
    let styles = r#"<style:style style:name="P1" style:family="paragraph"><style:text-properties fo:font-weight="bold"/></style:style>"#;
    let body = r#"<text:p text:style-name="P1">Forte</text:p>"#;

    assert_eq!(
        blocks_styled(styles, body),
        [Block::Paragraph(vec![bold("Forte")])]
    );
}

#[test]
fn neighbor_spans_with_same_emphasis_merge() {
    let styles = text_style("T1", r#"fo:font-weight="bold""#);
    let body = format!("<text:p>{}{}</text:p>", span("T1", "a"), span("T1", "b"));

    assert_eq!(
        blocks_styled(&styles, &body),
        [Block::Paragraph(vec![bold("ab")])]
    );
}

/// The blocks of the ODT with `named` styles in `styles.xml`, the
/// `automatic` ones in `content.xml` and the `body`.
fn blocks_named(named: &str, automatic: &str, body: &str) -> Vec<Block> {
    let styles = styles_xml(named);
    let bytes = odt_with(body, automatic, &[("styles.xml", styles.as_bytes())]);
    read_odt(&bytes).unwrap().blocks
}

/// A style `name` of `family` with `parent` and the `properties`.
fn style(name: &str, parent: Option<&str>, properties: &str) -> String {
    let parent = parent.map_or(String::new(), |p| {
        format!(r#" style:parent-style-name="{p}""#)
    });
    format!(
        r#"<style:style style:name="{name}" style:family="text"{parent}><style:text-properties {properties}/></style:style>"#
    )
}

const BOLD: &str = r#"fo:font-weight="bold""#;
const ITALIC: &str = r#"fo:font-style="italic""#;

fn one_span(style: &str) -> String {
    format!("<text:p>{}</text:p>", span(style, "x"))
}

fn para_of(inline: Inline) -> Vec<Block> {
    vec![Block::Paragraph(vec![inline])]
}

#[test]
fn style_is_looked_up_in_automatic_then_named_styles() {
    let named = style("T1", None, ITALIC) + &style("T2", None, BOLD);
    let automatic = style("T1", None, BOLD);

    let body = one_span("T1") + &one_span("T2");
    let expected = [para_of(bold("x")), para_of(bold("x"))].concat();
    assert_eq!(blocks_named(&named, &automatic, &body), expected);
}

#[test]
fn automatic_style_counts_by_its_parent() {
    let named = style("Strong", None, BOLD);
    let automatic = style("T1", Some("Strong"), "");

    assert_eq!(
        blocks_named(&named, &automatic, &one_span("T1")),
        para_of(bold("x"))
    );
}

#[test]
fn nearest_style_in_the_chain_overrides_the_parent() {
    let named = style("Strong", None, BOLD);
    let automatic = style("T1", Some("Strong"), r#"fo:font-weight="normal""#);

    assert_eq!(
        blocks_named(&named, &automatic, &one_span("T1")),
        para_of(text("x"))
    );
}

#[test]
fn internal_style_name_counts_not_display_name() {
    let named = r#"<style:style style:name="Texto_20_forte" style:display-name="Texto forte" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#;
    let body = one_span("Texto_20_forte") + &one_span("Texto forte");

    let expected = [para_of(bold("x")), para_of(text("x"))].concat();
    assert_eq!(blocks_named(named, "", &body), expected);
}

/// A chain of `length` text styles, each the parent of the one before,
/// where only the last one (the farthest ancestor) is bold.
fn chain_with_bold_at_the_end(length: usize) -> String {
    (1..=length)
        .map(|n| {
            let parent = (n < length).then(|| format!("C{}", n + 1));
            style(
                &format!("C{n}"),
                parent.as_deref(),
                if n == length { BOLD } else { "" },
            )
        })
        .collect()
}

#[test]
fn style_inheritance_stops_after_sixteen_levels() {
    let at_sixteen = chain_with_bold_at_the_end(16);
    let at_seventeen = chain_with_bold_at_the_end(17);

    assert_eq!(
        blocks_styled(&at_sixteen, &one_span("C1")),
        para_of(bold("x"))
    );
    assert_eq!(
        blocks_styled(&at_seventeen, &one_span("C1")),
        para_of(text("x"))
    );
}

#[test]
fn circular_style_chain_stops_without_hanging() {
    let automatic = style("A", Some("B"), "") + &style("B", Some("A"), BOLD);

    assert_eq!(
        blocks_styled(&automatic, &one_span("A")),
        para_of(bold("x"))
    );
}

fn styled_para(style: &str, content: &str) -> String {
    format!(r#"<text:p text:style-name="{style}">{content}</text:p>"#)
}

#[test]
fn quotations_paragraphs_become_one_quote() {
    let automatic = r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Quotations"/>"#;
    let body = styled_para("Quotations", "Um.")
        + &styled_para("P1", "Dois.")
        + "<text:p>Fora.</text:p>"
        + &styled_para("Quotations", "Outra.");

    let expected = [
        Block::Quote(vec![para("Um."), para("Dois.")]),
        para("Fora."),
        Block::Quote(vec![para("Outra.")]),
    ];
    assert_eq!(blocks_styled(automatic, &body), expected);
}

#[test]
fn preformatted_paragraphs_become_one_code_block_keeping_spaces() {
    let pre = "Preformatted_20_Text";
    let body = styled_para(pre, "fn<text:s/>main<text:tab/>x")
        + &styled_para(pre, r#"<text:s text:c="4"/>y"#)
        + "<text:p>Fora.</text:p>";

    let code = Block::Code {
        language: None,
        text: "fn main\tx\n    y".to_string(),
    };
    assert_eq!(blocks(&body), [code, para("Fora.")]);
}

#[test]
fn text_a_becomes_link_to_its_href() {
    let body = r##"<text:p>Veja <text:a xlink:href="https://folio.app/x">aqui</text:a> e <text:a xlink:href="#ancora">ali</text:a>.</text:p>"##;

    let link = |target: &str, label: &str| Inline::Link {
        target: target.to_string(),
        content: vec![text(label)],
    };
    let expected = Block::Paragraph(vec![
        text("Veja "),
        link("https://folio.app/x", "aqui"),
        text(" e "),
        link("#ancora", "ali"),
        text("."),
    ]);
    assert_eq!(blocks(body), [expected]);
}

#[test]
fn sections_bookmarks_and_soft_page_breaks_are_transparent() {
    let body = concat!(
        r#"<text:section text:name="S1"><text:p>a</text:p><text:bookmark text:name="x"/>"#,
        "<text:p>b<text:soft-page-break/>c<text:bookmark-start/>d<text:bookmark-end/>",
        r#"<text:reference-mark text:name="r"/></text:p></text:section>"#,
    );

    assert_eq!(blocks(body), [para("a"), para("bcd")]);
}

#[test]
fn fields_show_their_recorded_text() {
    let body = "<text:p>Pág <text:page-number>3</text:page-number> de <text:date>01/02/2020</text:date></text:p>";

    assert_eq!(blocks(body), [para("Pág 3 de 01/02/2020")]);
}

#[test]
fn table_of_contents_body_becomes_paragraphs_and_its_title_a_heading() {
    let body = concat!(
        "<text:table-of-content><text:table-of-content-source>",
        "<text:index-title-template>Modelo</text:index-title-template>",
        "</text:table-of-content-source><text:index-body><text:index-title>",
        r#"<text:p text:style-name="Contents_20_Heading">Sumário</text:p></text:index-title>"#,
        "<text:p>Cap 1<text:tab/>3</text:p></text:index-body></text:table-of-content>",
    );

    assert_eq!(blocks(body), [heading(1, "Sumário"), para("Cap 1 3")]);
}

#[test]
fn notes_annotations_and_tracked_changes_are_not_text() {
    let body = concat!(
        "<text:tracked-changes><text:changed-region><text:deletion>",
        "<text:p>Apagado</text:p></text:deletion></text:changed-region></text:tracked-changes>",
        r#"<text:p>A<text:note text:note-class="footnote"><text:note-citation>1</text:note-citation>"#,
        "<text:note-body><text:p>Nota</text:p></text:note-body></text:note>B",
        "<office:annotation><dc:creator>x</dc:creator><text:p>Comentário</text:p></office:annotation>",
        "C</text:p>",
    );

    assert_eq!(blocks(body), [para("ABC")]);
}

#[test]
fn unknown_elements_are_crossed_keeping_their_children() {
    let body = concat!(
        "<text:mystery><text:p>a<text:odd>b<text:span>c</text:span></text:odd></text:p></text:mystery>",
        "<text:p>d</text:p>",
    );

    assert_eq!(blocks(body), [para("abc"), para("d")]);
}

fn is_read_failed(result: Result<impl std::fmt::Debug, ReadError>) -> bool {
    matches!(result, Err(ReadError::Failed(_)))
}

#[test]
fn truncated_zip_is_read_failed() {
    let bytes = odt("<text:p>a</text:p>");

    assert!(is_read_failed(read_odt(&bytes[..bytes.len() / 2])));
}

#[test]
fn broken_content_xml_is_read_failed() {
    let bytes = odt("<text:p>a</text:span>");

    assert!(is_read_failed(read_odt(&bytes)));
}

#[test]
fn missing_content_xml_is_read_failed() {
    let bytes = zip_of(&[("mimetype", b"application/vnd.oasis.opendocument.text")]);

    assert!(is_read_failed(read_odt(&bytes)));
}

#[test]
fn hundred_thousand_nested_elements_fail_without_overflowing_the_stack() {
    let body = format!("<text:p>{}x</text:p>", "<text:span>".repeat(100_000));

    assert!(is_read_failed(read_odt(&odt(&body))));
}

#[test]
fn package_inflating_past_the_limit_is_read_failed() {
    let zeros = vec![0u8; 1024 * 1024];
    let bomb = odt_with("<text:p>a</text:p>", "", &[("Pictures/zeros.bin", &zeros)]);

    assert!(is_read_failed(read_odt_within(&bomb, 64 * 1024)));
}

fn pages(pages: u32) -> Metadata {
    Metadata {
        pages: Some(pages),
        ..Metadata::default()
    }
}

#[test]
fn page_count_comes_from_document_statistic() {
    let meta = meta_xml(r#"<meta:document-statistic meta:page-count="7"/>"#);
    let bytes = odt_with("", "", &[("meta.xml", meta.as_bytes())]);

    assert_eq!(read_odt_metadata(&bytes).unwrap(), pages(7));
}

#[test]
fn odt_without_meta_xml_has_only_pages() {
    assert_eq!(
        read_odt_metadata(&odt("<text:p>a</text:p>")).unwrap(),
        pages(1)
    );
}
