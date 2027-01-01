//! The `office:text` body of `content.xml`, as model blocks.

use std::cell::Cell;

use super::super::{Element, ReadError};
use super::frames::{self, Copies, Media, Part};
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
    PageBreak,
    /// A paragraph that shows nothing: no block, but it ends a run.
    Break,
}

/// The blocks of the children of `parent`; an element the reader does not
/// know is crossed, its children entering in its place.
pub fn blocks_of(
    parent: &Element,
    styles: &Styles,
    media: &Media,
) -> Result<Vec<Block>, ReadError> {
    let cells = Cell::new(0);
    let bytes = Cell::new(0);
    let copies = Copies::default();
    let ctx = Ctx {
        styles,
        media,
        list_style: None,
        depth: 0,
        cells: &cells,
        bytes: &bytes,
        copies: &copies,
    };
    Ok(without_stray_breaks(merge(flow_of(parent, ctx)?)))
}

/// What the blocks of an element need to know about where they are.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub styles: &'a Styles,
    pub media: &'a Media,
    /// The `text:list-style` of the list being read, with its depth (1 for
    /// a list outside any other).
    pub list_style: Option<&'a str>,
    pub depth: usize,
    /// The cells of all the tables read so far.
    pub cells: &'a Cell<u64>,
    /// The bytes of text those cells hold, repetitions counted.
    pub bytes: &'a Cell<u64>,
    /// What cut paragraphs may still copy.
    pub(super) copies: &'a Copies,
}

/// The blocks of a list item, cell or text box: page breaks only exist at
/// the top level of the document, so they are dropped here.
pub fn flow_blocks(parent: &Element, ctx: Ctx) -> Result<Vec<Block>, ReadError> {
    let mut blocks = merge(flow_of(parent, ctx)?);
    blocks.retain(|block| *block != Block::PageBreak);
    Ok(blocks)
}

fn flow_of(parent: &Element, ctx: Ctx) -> Result<Vec<Flow>, ReadError> {
    let mut flow = Vec::new();
    for element in parent.elements() {
        match element.name.as_str() {
            "p" => flow.extend(paragraph(element, ctx)?),
            "frame" => flow.extend(frame_flow(element, ctx)?),
            "h" => flow.extend(heading_flow(element, ctx)?),
            "index-title" => flow.extend(index_title(element, ctx)?),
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
            (Flow::PageBreak, _) => blocks.push(Block::PageBreak),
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
        Flow::Break | Flow::PageBreak => unreachable!("a break makes no block"),
        Flow::Quote(block) => Block::Quote(vec![block]),
        Flow::Code(text) => Block::Code {
            language: None,
            text,
        },
    }
}

/// The paragraph `p` between the page breaks its style asks for.
fn paragraph(p: &Element, ctx: Ctx) -> Result<Vec<Flow>, ReadError> {
    Ok(with_breaks(p, ctx.styles, paragraph_parts(p, ctx)?))
}

/// `flow`, the content of `p`, with the page breaks of the style of `p`.
fn with_breaks(p: &Element, styles: &Styles, flow: Vec<Flow>) -> Vec<Flow> {
    let (before, after) = styles.page_breaks(p.attribute("style-name"));
    let before = before.then_some(Flow::PageBreak);
    let after = after.then_some(Flow::PageBreak);
    before.into_iter().chain(flow).chain(after).collect()
}

/// The heading `h`, with the blocks of the frames it holds right after it.
fn heading_flow(h: &Element, ctx: Ctx) -> Result<Vec<Flow>, ReadError> {
    let mut flow = vec![heading(h, ctx.styles).map_or(Flow::Break, Flow::Block)];
    flow.extend(frames_after(h, ctx)?);
    Ok(with_breaks(h, ctx.styles, flow))
}

/// The blocks of the frames inside `element`, in order.
fn frames_after(element: &Element, ctx: Ctx) -> Result<Vec<Flow>, ReadError> {
    let mut flow = Vec::new();
    for frame in frames::frames_in(element) {
        flow.extend(frame_flow(frame, ctx)?);
    }
    Ok(flow)
}

/// The paragraph `p`, cut in two where a frame stands in the middle of it.
fn paragraph_parts(p: &Element, ctx: Ctx) -> Result<Vec<Flow>, ReadError> {
    if !frames::contains_frame(p) {
        return Ok(vec![paragraph_flow(p, ctx.styles)]);
    }
    let mut flow = Vec::new();
    for part in frames::split(p, ctx.copies)? {
        match part {
            Part::Content(piece) => flow.push(piece_flow(&piece, ctx.styles)),
            Part::Frame(frame) => flow.extend(frame_flow(frame, ctx)?),
        }
    }
    Ok(flow)
}

/// A piece of a paragraph a frame cut: a blank one shows nothing, code
/// included.
fn piece_flow(piece: &Element, styles: &Styles) -> Flow {
    match paragraph_flow(piece, styles) {
        Flow::Code(text) if text.trim().is_empty() => Flow::Break,
        flow => flow,
    }
}

fn frame_flow(frame: &Element, ctx: Ctx) -> Result<Vec<Flow>, ReadError> {
    let blocks = frames::frame_blocks(frame, ctx)?;
    Ok(blocks.into_iter().map(Flow::Block).collect())
}

fn paragraph_flow(p: &Element, styles: &Styles) -> Flow {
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
fn index_title(title: &Element, ctx: Ctx) -> Result<Vec<Flow>, ReadError> {
    let mut flow = Vec::new();
    for p in title.elements() {
        let mut own: Vec<Flow> = heading(p, ctx.styles)
            .map(Flow::Block)
            .into_iter()
            .collect();
        own.extend(frames_after(p, ctx)?);
        flow.extend(with_breaks(p, ctx.styles, own));
    }
    Ok(flow)
}

/// A heading of the outline level of `h`, 1 without one.
fn heading(h: &Element, styles: &Styles) -> Option<Block> {
    let content = inlines_of(h, styles, Look::default());
    let level = h.attribute("outline-level");
    let level = level.and_then(|v| v.parse::<u64>().ok());
    let level = u8::try_from(level.unwrap_or(1).clamp(1, 6)).unwrap_or(6);
    (!is_blank(&content)).then_some(Block::Heading { level, content })
}

/// The blocks without a page break at the start or the end, and with one
/// where a run of them stood.
fn without_stray_breaks(mut blocks: Vec<Block>) -> Vec<Block> {
    blocks.dedup_by(|a, b| *a == Block::PageBreak && *b == Block::PageBreak);
    let is_break = |block: &Block| *block == Block::PageBreak;
    while blocks.last().is_some_and(is_break) {
        blocks.pop();
    }
    let start = blocks.iter().take_while(|block| is_break(block)).count();
    blocks.drain(..start);
    blocks
}
