//! `text:list` as a model list (spec 16): ordered by the list style, with
//! the lists inside an item nested in it.

use super::super::{Element, ReadError};
use super::body::{Ctx, flow_blocks};
use crate::model::Block;

/// The list of `list`, or none when it has no items.
pub fn list(list: &Element, ctx: Ctx) -> Result<Option<Block>, ReadError> {
    let depth = ctx.depth + 1;
    let style = list
        .attribute("style-name")
        .or(ctx.list_style)
        .or_else(|| paragraph_list_style(list, ctx));
    let inner = Ctx {
        list_style: style,
        depth,
        ..ctx
    };
    let mut items = Vec::new();
    for item in list.elements() {
        items.push(flow_blocks(item, inner)?);
    }
    let ordered = ctx.styles.is_ordered(style, depth);
    Ok((!items.is_empty()).then_some(Block::List { ordered, items }))
}

/// The list style of the paragraph style of the first item of `list`.
fn paragraph_list_style<'a>(list: &'a Element, ctx: Ctx<'a>) -> Option<&'a str> {
    let item = list.elements().next()?;
    let paragraph = item.elements().find(|e| e.name == "p" || e.name == "h")?;
    ctx.styles
        .paragraph_list_style(paragraph.attribute("style-name"))
}
