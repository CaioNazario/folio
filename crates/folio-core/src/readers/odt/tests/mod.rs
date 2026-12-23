use super::test_odt::{meta_xml, odt, odt_styled, odt_with, styles_xml};
use super::{read_odt, read_odt_metadata, read_odt_within};
use crate::model::{Block, Inline, Metadata};
use crate::readers::{ReadError, test_docx::zip_of};

mod elements;
mod emphasis;
mod errors;
mod headings;
mod images;
mod lists;
mod metadata;
mod page_breaks;
mod pages;
mod paragraphs;
mod quotes_and_code;
mod spaces;
mod styles;
mod tables;
mod typography;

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

fn heading(level: u8, content: &str) -> Block {
    Block::Heading {
        level,
        content: vec![text(content)],
    }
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

fn styled_para(style: &str, content: &str) -> String {
    format!(r#"<text:p text:style-name="{style}">{content}</text:p>"#)
}

fn is_read_failed(result: Result<impl std::fmt::Debug, ReadError>) -> bool {
    matches!(result, Err(ReadError::Failed(_)))
}

fn pages(pages: u32) -> Metadata {
    Metadata {
        pages: Some(pages),
        pages_estimated: Some(false),
        ..Metadata::default()
    }
}
