//! `table:table` as a simple model table (spec 16): rows of cells, each
//! cell's paragraphs joined by line breaks.

use super::super::{Element, ReadError};
use super::body::Ctx;
use super::frames::frames_in;
use super::inlines::{inlines_of, is_blank, is_left_out};
use super::styles::Look;
use crate::model::{Block, Inline};
use crate::size_limit::MAX_DOCUMENT_BYTES;

/// An item and how many times in a row it appears.
pub(super) struct Run<T> {
    pub(super) item: T,
    pub(super) count: u64,
}

/// How many cells all the tables of a document hold, at most.
pub(super) const MAX_CELLS: u64 = 1_000_000;

/// The memory a row takes before any of its cells.
const ROW_BYTES: u64 = std::mem::size_of::<Vec<Vec<Inline>>>() as u64;

type Cells = Vec<Run<Vec<Inline>>>;

/// The rows of a table, each a run of cells of any kind.
pub(super) type Rows<T> = Vec<Run<Vec<Run<T>>>>;

/// The table of `table`.
pub fn table(table: &Element, ctx: Ctx) -> Result<Option<Block>, ReadError> {
    let mut runs = Vec::new();
    collect_rows(table, &|cell| cell_run(cell, ctx), &mut runs);
    drop_trailing_repetitions(&mut runs, Vec::is_empty);
    count_cells(&runs, ctx)?;
    if runs.is_empty() {
        return Ok(None);
    }
    Ok(Some(Block::Table {
        rows: expand(&runs),
    }))
}

/// The rows below `parent`, the ones in header or group elements included.
pub(super) fn collect_rows<'e, T>(
    parent: &'e Element,
    cell: &dyn Fn(&'e Element) -> Run<T>,
    rows: &mut Rows<T>,
) {
    for element in parent.elements() {
        match element.name.as_str() {
            "table-row" => rows.push(Run {
                item: element.elements().map(cell).collect(),
                count: repeated(element, "number-rows-repeated"),
            }),
            "table-header-rows" | "table-row-group" | "table-rows" => {
                collect_rows(element, cell, rows);
            }
            _ => {}
        }
    }
}

fn cell_run(element: &Element, ctx: Ctx) -> Run<Vec<Inline>> {
    Run {
        item: cell(element, ctx),
        count: cell_repeats(element),
    }
}

/// How many columns a cell element covers by repeating.
pub(super) fn cell_repeats(element: &Element) -> u64 {
    repeated(element, "number-columns-repeated")
}

/// How many times the element repeats: 1 without a valid attribute.
pub(super) fn repeated(element: &Element, attribute: &str) -> u64 {
    let count = element.attribute(attribute).and_then(|v| v.parse().ok());
    count.unwrap_or(1).max(1)
}

/// Drops the empty repetitions that end each row and the table, which an
/// editor writes to fill the sheet it shows.
pub(super) fn drop_trailing_repetitions<T>(rows: &mut Rows<T>, is_empty: impl Fn(&T) -> bool) {
    for row in rows.iter_mut() {
        while row
            .item
            .last()
            .is_some_and(|cell| cell.count > 1 && is_empty(&cell.item))
        {
            row.item.pop();
        }
    }
    while rows
        .last()
        .is_some_and(|row| row.count > 1 && row.item.iter().all(|c| is_empty(&c.item)))
    {
        rows.pop();
    }
}

/// Adds the cells of `rows`, and the text they hold, to the document's
/// totals, failing past a limit before any cell is built.
fn count_cells(rows: &Rows<Vec<Inline>>, ctx: Ctx) -> Result<(), ReadError> {
    let bytes = rows
        .iter()
        .map(|row| row_total(row, ROW_BYTES, |cell| text_bytes(cell)));
    let bytes = total(ctx.bytes, bytes);
    count_cells_only(rows, ctx.cells)?;
    if bytes > MAX_DOCUMENT_BYTES {
        return Err(too_big());
    }
    Ok(())
}

/// Adds the cells of `rows` to `counter`, failing past [`MAX_CELLS`].
pub(super) fn count_cells_only<T>(
    rows: &Rows<T>,
    counter: &std::cell::Cell<u64>,
) -> Result<(), ReadError> {
    let cells = rows.iter().map(|row| row_total(row, 1, |_| 1));
    if total(counter, cells) > MAX_CELLS {
        return Err(too_big());
    }
    Ok(())
}

pub(super) fn too_big() -> ReadError {
    ReadError::Failed("the tables hold too many cells or too much text".to_string())
}

/// What `weight` gives for the cells of a row, repetitions counted, plus
/// at least `floor` for the row, so a row without cells counts as well.
fn row_total<T>(row: &Run<Vec<Run<T>>>, floor: u64, weight: impl Fn(&T) -> u64) -> u64 {
    let width = row.item.iter().fold(0u64, |sum, cell| {
        sum.saturating_add(weight(&cell.item).saturating_mul(cell.count))
    });
    width.max(floor).saturating_mul(row.count)
}

/// Adds `amounts` to `counter` and returns the new total.
fn total(counter: &std::cell::Cell<u64>, amounts: impl Iterator<Item = u64>) -> u64 {
    let total = amounts.fold(counter.get(), u64::saturating_add);
    counter.set(total);
    total
}

fn text_bytes(inlines: &[Inline]) -> u64 {
    inlines.iter().map(inline_bytes).sum()
}

/// The memory of an inline: its own size and what it keeps on the heap.
fn inline_bytes(inline: &Inline) -> u64 {
    let own = std::mem::size_of::<Inline>() as u64;
    own + match inline {
        Inline::Text(text) | Inline::Code(text) => text.len() as u64,
        Inline::Bold(inner) | Inline::Italic(inner) => text_bytes(inner),
        Inline::Link { target, content } => target.len() as u64 + text_bytes(content),
        Inline::LineBreak => 0,
    }
}

fn expand(rows: &[Run<Cells>]) -> Vec<Vec<Vec<Inline>>> {
    let mut expanded = Vec::new();
    for row in rows {
        let cells: Vec<Vec<Inline>> = row.item.iter().flat_map(repeat).collect();
        for _ in 0..row.count {
            expanded.push(cells.clone());
        }
    }
    expanded
}

fn repeat(run: &Run<Vec<Inline>>) -> impl Iterator<Item = Vec<Inline>> {
    (0..run.count).map(|_| run.item.clone())
}

fn cell(cell: &Element, ctx: Ctx) -> Vec<Inline> {
    let mut paragraphs = Vec::new();
    collect_paragraphs(cell, ctx, &mut paragraphs);
    let mut joined = Vec::new();
    for (index, paragraph) in paragraphs.into_iter().enumerate() {
        if index > 0 {
            joined.push(Inline::LineBreak);
        }
        joined.extend(paragraph);
    }
    joined
}

/// The inlines of each paragraph or heading below `parent`.
fn collect_paragraphs(parent: &Element, ctx: Ctx, out: &mut Vec<Vec<Inline>>) {
    for element in parent.elements() {
        match element.name.as_str() {
            "p" | "h" => {
                out.extend(paragraph(element, ctx));
                frames_in(element)
                    .into_iter()
                    .for_each(|frame| collect_paragraphs(frame, ctx, out));
            }
            name if is_left_out(name) => {}
            _ => collect_paragraphs(element, ctx, out),
        }
    }
}

/// The inlines of a paragraph of a cell, none when it shows nothing.
fn paragraph(element: &Element, ctx: Ctx) -> Option<Vec<Inline>> {
    let look = ctx
        .styles
        .look(element.attribute("style-name"), Look::default());
    let inlines = inlines_of(element, ctx.styles, look);
    (!is_blank(&inlines)).then_some(inlines)
}
