//! `table:table` as a visual table (spec 16): the grid the paginated
//! composition lays out, read with the repetition rules and the limits of
//! the semantic reader.

use std::cell::Cell;

use super::super::{Element, ReadError};
use super::inlines::is_xml_space;
use super::styles::Styles;
use super::tables::{
    Rows, Run, cell_repeats, collect_rows, count_cells_only, drop_trailing_repetitions, repeated,
};
use super::visual_blocks::{VisualBlock, VisualCell, VisualTable};

/// What reading the cells of a table needs: the styles, the cells read so
/// far, and how to read the blocks of one cell.
pub(super) struct Reader<'a> {
    pub styles: &'a Styles,
    pub cells: &'a Cell<u64>,
    pub blocks: &'a dyn Fn(&Element) -> Result<Vec<VisualBlock>, ReadError>,
}

/// The table of `table`, or none when it has no rows.
pub(super) fn table(table: &Element, reader: &Reader) -> Result<Option<VisualBlock>, ReadError> {
    let mut rows: Rows<&Element> = Vec::new();
    collect_rows(table, &|cell| cell_run(cell), &mut rows);
    drop_trailing_repetitions(&mut rows, is_filler);
    count_cells_only(&rows, reader.cells)?;
    if rows.is_empty() {
        return Ok(None);
    }
    let width = width_of(&rows);
    let columns = columns_of(table, reader.styles, width);
    let rows = build_rows(&rows, width, reader)?;
    Ok(Some(VisualBlock::Table(VisualTable { columns, rows })))
}

fn cell_run(element: &Element) -> Run<&Element> {
    Run {
        item: element,
        count: cell_repeats(element),
    }
}

/// A cell without text or frames: the filler an editor writes at the end.
fn is_filler(cell: &&Element) -> bool {
    let blank = cell.descendants("p").iter().all(|p| text_is_blank(p));
    blank && cell.descendants("frame").is_empty() && cell.descendants("table").is_empty()
}

fn text_is_blank(paragraph: &Element) -> bool {
    let text = paragraph.text();
    text.trim_matches(is_xml_space).is_empty() && paragraph.elements().next().is_none()
}

/// The most columns a row covers, covered cells included.
fn width_of(rows: &Rows<&Element>) -> u64 {
    let width = |row: &Run<Vec<Run<&Element>>>| row.item.iter().map(|c| c.count).sum::<u64>();
    rows.iter().map(width).max().unwrap_or(0)
}

/// The width of each column up to `width`, from its style.
fn columns_of(table: &Element, styles: &Styles, width: u64) -> Vec<Option<f32>> {
    let mut columns = Vec::new();
    collect_columns(table, styles, width, &mut columns);
    columns.resize(width as usize, None);
    columns
}

fn collect_columns(parent: &Element, styles: &Styles, width: u64, out: &mut Vec<Option<f32>>) {
    for element in parent.elements() {
        match element.name.as_str() {
            "table-column" => {
                let room = (width as usize).saturating_sub(out.len());
                let count = repeated(element, "number-columns-repeated").min(room as u64);
                let size = styles.column_width(element.attribute("style-name"));
                out.extend((0..count).map(|_| size));
            }
            "table-columns" | "table-header-columns" | "table-column-group" => {
                collect_columns(element, styles, width, out);
            }
            _ => {}
        }
    }
}

fn build_rows(
    rows: &Rows<&Element>,
    width: u64,
    reader: &Reader,
) -> Result<Vec<Vec<VisualCell>>, ReadError> {
    let total: u64 = rows.iter().map(|row| row.count).sum();
    let mut built = Vec::new();
    for run in rows {
        for _ in 0..run.count {
            let left = total - built.len() as u64;
            built.push(build_row(&run.item, width, left, reader)?);
        }
    }
    Ok(built)
}

/// The cells that start in a row; the covered ones only take their place.
fn build_row(
    cells: &[Run<&Element>],
    width: u64,
    rows_left: u64,
    reader: &Reader,
) -> Result<Vec<VisualCell>, ReadError> {
    let mut row = Vec::new();
    let mut position = 0u64;
    for run in cells {
        for _ in 0..run.count {
            let room = width.saturating_sub(position).max(1);
            if run.item.name == "table-cell" {
                row.push(build_cell(run.item, room, rows_left, reader)?);
            }
            position += 1;
        }
    }
    Ok(row)
}

fn build_cell(
    cell: &Element,
    room: u64,
    rows_left: u64,
    reader: &Reader,
) -> Result<VisualCell, ReadError> {
    let span = |name, limit: u64| repeated(cell, name).min(limit.max(1)) as u32;
    Ok(VisualCell {
        blocks: (reader.blocks)(cell)?,
        column_span: span("number-columns-spanned", room),
        row_span: span("number-rows-spanned", rows_left),
        bordered: reader.styles.is_bordered(cell.attribute("style-name")),
    })
}
