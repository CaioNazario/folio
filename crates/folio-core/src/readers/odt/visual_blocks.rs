//! The body of an ODT as visual blocks: paragraphs and the lists that
//! hold them, for paginated composition.

use std::cell::Cell;

use super::super::{Element, ReadError};
use super::frames::{Copies, Media};
use super::inlines::is_left_out;
use super::lists::list_style;
use super::styles::Styles;
use super::visual::{VisualParagraph, visual_paragraph};
use super::visual_frames::{self, VisualImage};
use super::visual_tables::{self, Reader};

/// A paragraph, or a list whose items hold blocks of their own.
#[derive(Debug, PartialEq)]
pub enum VisualBlock {
    Paragraph(VisualParagraph),
    List(VisualList),
    Table(VisualTable),
    Image(VisualImage),
}

/// A table: the width of each column, when the style gives one, and the
/// rows of cells that start in them.
#[derive(Debug, PartialEq)]
pub struct VisualTable {
    pub columns: Vec<Option<f32>>,
    pub rows: Vec<Vec<VisualCell>>,
}

#[derive(Debug, PartialEq)]
pub struct VisualCell {
    pub blocks: Vec<VisualBlock>,
    pub column_span: u32,
    pub row_span: u32,
    pub bordered: bool,
}

#[derive(Debug, PartialEq)]
pub struct VisualList {
    pub ordered: bool,
    pub items: Vec<Vec<VisualBlock>>,
}

#[cfg(test)]
impl VisualBlock {
    /// The paragraph of a block that is one.
    pub fn paragraph(&self) -> &VisualParagraph {
        match self {
            Self::Paragraph(paragraph) => paragraph,
            _ => panic!("not a paragraph"),
        }
    }
}

/// Where a block sits: whether its page breaks count, and the list it is
/// in (its style and depth).
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    pub page_breaks: bool,
    pub list_style: Option<&'a str>,
    pub depth: usize,
    /// The cells of all the tables read so far.
    pub cells: &'a Cell<u64>,
    pub media: &'a Media,
    /// What cut paragraphs may still copy.
    pub(super) copies: &'a Copies,
}

/// The blocks of a body that holds no pictures.
#[cfg(test)]
pub(super) fn blocks_of(body: &Element, styles: &Styles) -> Result<Vec<VisualBlock>, ReadError> {
    blocks_with(body, styles, &Media::default())
}

pub(super) fn blocks_with(
    body: &Element,
    styles: &Styles,
    media: &Media,
) -> Result<Vec<VisualBlock>, ReadError> {
    let cells = Cell::new(0);
    let copies = Copies::default();
    let place = Place {
        page_breaks: true,
        list_style: None,
        depth: 0,
        cells: &cells,
        media,
        copies: &copies,
    };
    let mut blocks = Vec::new();
    collect(body, styles, place, &mut blocks)?;
    Ok(blocks)
}

fn collect<'a>(
    parent: &'a Element,
    styles: &'a Styles,
    place: Place<'a>,
    blocks: &mut Vec<VisualBlock>,
) -> Result<(), ReadError> {
    for child in parent.elements() {
        match child.name.as_str() {
            "p" => blocks.extend(visual_frames::paragraph_parts(child, styles, place)?),
            "h" => blocks.extend(visual_frames::heading_parts(child, styles, place)),
            "list" => blocks.extend(list(child, styles, place)?),
            "table" => blocks.extend(table(child, styles, place)?),
            "frame" => frame(child, styles, place, blocks)?,
            name if !is_left_out(name) => collect(child, styles, place, blocks)?,
            _ => {}
        }
    }
    Ok(())
}

/// A frame: the blocks of its text box, or its picture.
fn frame<'a>(
    element: &'a Element,
    styles: &'a Styles,
    place: Place<'a>,
    blocks: &mut Vec<VisualBlock>,
) -> Result<(), ReadError> {
    if element.child("text-box").is_none() {
        blocks.extend(visual_frames::image_block(element, place.media));
        return Ok(());
    }
    let flat = Place {
        page_breaks: false,
        ..place
    };
    collect(element, styles, flat, blocks)
}

/// The table of `element`, its cells read as blocks of their own.
fn table<'a>(
    element: &'a Element,
    styles: &'a Styles,
    place: Place<'a>,
) -> Result<Option<VisualBlock>, ReadError> {
    let inner = Place {
        page_breaks: false,
        list_style: None,
        depth: 0,
        ..place
    };
    let cell_blocks = |cell: &Element| {
        let mut blocks = Vec::new();
        collect(cell, styles, inner, &mut blocks)?;
        Ok(blocks)
    };
    let reader = Reader {
        styles,
        cells: place.cells,
        blocks: &cell_blocks,
    };
    visual_tables::table(element, &reader)
}

pub(super) fn paragraph(element: &Element, styles: &Styles, place: Place) -> VisualBlock {
    let mut paragraph = visual_paragraph(element, styles);
    if !place.page_breaks {
        paragraph.page_breaks = (false, false);
    }
    VisualBlock::Paragraph(paragraph)
}

/// The list of `element`, or none when it has no items.
fn list<'a>(
    element: &'a Element,
    styles: &'a Styles,
    place: Place<'a>,
) -> Result<Option<VisualBlock>, ReadError> {
    let depth = place.depth + 1;
    let style = list_style(element, place.list_style, styles);
    let inner = Place {
        page_breaks: false,
        list_style: style,
        depth,
        ..place
    };
    let mut items = Vec::new();
    for item in element.elements() {
        let mut blocks = Vec::new();
        collect(item, styles, inner, &mut blocks)?;
        items.push(blocks);
    }
    let ordered = styles.is_ordered(style, depth);
    Ok((!items.is_empty()).then_some(VisualBlock::List(VisualList { ordered, items })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readers::{
        Package, read_odt, read_odt_paged_source,
        test_odt::{odt, odt_styled},
    };

    #[test]
    fn list_becomes_a_visual_list_block() {
        let body = "<text:list><text:list-item><text:p>A</text:p></text:list-item>\
                    <text:list-item><text:p>B</text:p></text:list-item></text:list>";
        let source = read_odt_paged_source(&odt(body)).unwrap();

        let [VisualBlock::List(list)] = source.blocks.as_slice() else {
            panic!("one list block, got {:?}", source.blocks);
        };
        assert!(!list.ordered);
        assert_eq!(list.items.len(), 2);
        assert!(matches!(
            list.items[0].as_slice(),
            [VisualBlock::Paragraph(_)]
        ));
    }

    #[test]
    fn table_becomes_a_visual_table_block() {
        let row = |a: &str, b: &str| {
            format!(
                "<table:table-row><table:table-cell><text:p>{a}</text:p></table:table-cell>\
                 <table:table-cell><text:p>{b}</text:p></table:table-cell></table:table-row>"
            )
        };
        let body = format!(
            "<table:table>{}{}</table:table>",
            row("A1", "B1"),
            row("A2", "B2")
        );
        let source = read_odt_paged_source(&odt(&body)).unwrap();

        let [VisualBlock::Table(table)] = source.blocks.as_slice() else {
            panic!("one table block, got {:?}", source.blocks);
        };
        assert_eq!(table.rows.len(), 2);
        assert!(table.rows.iter().all(|row| row.len() == 2));
    }

    fn bordered_cell(style: &str) -> bool {
        let styles = format!(
            r#"<style:style style:name="C" style:family="table-cell"><style:table-cell-properties {style}/></style:style>"#
        );
        let cell =
            r#"<table:table-cell table:style-name="C"><text:p>x</text:p></table:table-cell>"#;
        let body = format!("<table:table><table:table-row>{cell}</table:table-row></table:table>");
        let source = read_odt_paged_source(&odt_styled(&styles, &body)).unwrap();
        let [VisualBlock::Table(table)] = source.blocks.as_slice() else {
            panic!("one table block, got {:?}", source.blocks);
        };
        table.rows[0][0].bordered
    }

    #[test]
    fn table_cell_border_follows_its_style() {
        assert!(bordered_cell(r##"fo:border="0.5pt solid #000000""##));
        assert!(!bordered_cell(r#"fo:border="none""#));
    }

    #[test]
    fn table_repetition_past_the_limit_fails_like_the_semantic_reader() {
        let cell = "<table:table-cell><text:p>x</text:p></table:table-cell>";
        let big = format!(
            r#"<table:table-row table:number-rows-repeated="1000001">{cell}</table:table-row>"#
        );
        let table = format!("<table:table>{big}</table:table>");
        let bytes = odt(&table);
        let expected = read_odt(&bytes).err();
        let content = Package::open(&bytes).unwrap().xml("content.xml").unwrap();
        let styles = Styles::of(&content, None);
        let body = super::super::body_text(&content).unwrap();

        assert!(expected.is_some());
        assert_eq!(blocks_of(body, &styles).err(), expected);
    }
}
