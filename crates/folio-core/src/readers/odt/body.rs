//! The `office:text` body of `content.xml`, as model blocks.

use std::cell::Cell;

use super::super::{Element, ReadError};
use super::inlines::{inlines_of, is_blank, is_left_out};
use super::lists;
use super::styles::{Look, Styles};
use super::tables;
use crate::model::{Block, Inline};

/// A block on its way to the model: quotes and code lines still wait for
/// the neighbors they merge with.
enum Flow {
    Block(Block),
    Quote(Block),
    Code(String),
    /// A paragraph that shows nothing: no block, but it ends a run.
    Break,
}

/// The blocks of the children of `parent`; an element the reader does not
/// know is crossed, its children entering in its place.
pub fn blocks_of(parent: &Element, styles: &Styles) -> Result<Vec<Block>, ReadError> {
    let cells = Cell::new(0);
    let bytes = Cell::new(0);
    let ctx = Ctx {
        styles,
        list_style: None,
        depth: 0,
        cells: &cells,
        bytes: &bytes,
    };
    Ok(merge(flow_of(parent, ctx)?))
}

/// What the blocks of an element need to know about where they are.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub styles: &'a Styles,
    /// The `text:list-style` of the list being read, with its depth (1 for
    /// a list outside any other).
    pub list_style: Option<&'a str>,
    pub depth: usize,
    /// The cells of all the tables read so far.
    pub cells: &'a Cell<u64>,
    /// The bytes of text those cells hold, repetitions counted.
    pub bytes: &'a Cell<u64>,
}

pub fn flow_blocks(parent: &Element, ctx: Ctx) -> Result<Vec<Block>, ReadError> {
    Ok(merge(flow_of(parent, ctx)?))
}

fn flow_of(parent: &Element, ctx: Ctx) -> Result<Vec<Flow>, ReadError> {
    let styles = ctx.styles;
    let mut flow = Vec::new();
    for element in parent.elements() {
        match element.name.as_str() {
            "p" => flow.push(paragraph(element, styles)),
            "h" => flow.push(heading(element, styles).map_or(Flow::Break, Flow::Block)),
            "index-title" => flow.extend(index_title(element, styles)),
            "list" => flow.extend(lists::list(element, ctx)?.map(Flow::Block)),
            "table" => flow.extend(tables::table(element, ctx)?.map(Flow::Block)),
            name if is_left_out(name) => {}
            _ => flow.extend(flow_of(element, ctx)?),
        }
    }
    Ok(flow)
}

/// The flow with each run of quote paragraphs as one quote and each run
/// of code lines as one code block.
fn merge(flow: Vec<Flow>) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut open = false;
    for item in flow {
        let last = if open { blocks.last_mut() } else { None };
        open = matches!(item, Flow::Quote(_) | Flow::Code(_));
        match (item, last) {
            (Flow::Break, _) => {}
            (Flow::Quote(block), Some(Block::Quote(inner))) => inner.push(block),
            (Flow::Code(line), Some(Block::Code { text, .. })) => {
                text.push('\n');
                text.push_str(&line);
            }
            (item, _) => blocks.push(block_of(item)),
        }
    }
    blocks
}

fn block_of(item: Flow) -> Block {
    match item {
        Flow::Block(block) => block,
        Flow::Break => unreachable!("a break makes no block"),
        Flow::Quote(block) => Block::Quote(vec![block]),
        Flow::Code(text) => Block::Code {
            language: None,
            text,
        },
    }
}

fn paragraph(p: &Element, styles: &Styles) -> Flow {
    let look = styles.look(p.attribute("style-name"), Look::default());
    let content = inlines_of(p, styles, look);
    match look {
        Look { code: true, .. } => Flow::Code(plain_text(&content)),
        _ if is_blank(&content) => Flow::Break,
        Look { quote: true, .. } => Flow::Quote(Block::Paragraph(content)),
        _ => Flow::Block(Block::Paragraph(content)),
    }
}

fn plain_text(inlines: &[Inline]) -> String {
    inlines
        .iter()
        .map(|inline| match inline {
            Inline::Text(text) | Inline::Code(text) => text.clone(),
            Inline::Bold(inner) | Inline::Italic(inner) => plain_text(inner),
            Inline::Link { content, .. } => plain_text(content),
            Inline::LineBreak => "\n".to_string(),
        })
        .collect()
}

/// The title of an index: its paragraphs are headings, like any `text:h`.
fn index_title(title: &Element, styles: &Styles) -> Vec<Flow> {
    let headings = title.elements().map(|p| heading(p, styles));
    headings.flatten().map(Flow::Block).collect()
}

/// A heading of the outline level of `h`, 1 without one.
fn heading(h: &Element, styles: &Styles) -> Option<Block> {
    let content = inlines_of(h, styles, Look::default());
    let level = h.attribute("outline-level");
    let level = level.and_then(|v| v.parse::<u64>().ok());
    let level = u8::try_from(level.unwrap_or(1).clamp(1, 6)).unwrap_or(6);
    (!is_blank(&content)).then_some(Block::Heading { level, content })
}
