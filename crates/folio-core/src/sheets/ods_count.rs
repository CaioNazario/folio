//! What `calamine` would allocate for an ODS, counted before it reads the
//! file (spec 12, "Limites"): it builds every sheet of an ODS at once, as a
//! dense grid.

use std::collections::HashSet;
use std::io::{Cursor, Read};

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use zip::ZipArchive;

use crate::readers::ReadError;

/// The cells `calamine` would hold for the ODS in `bytes`, summed over its
/// sheets.
pub fn ods_cells(bytes: &[u8]) -> Result<u64, ReadError> {
    let content = content_xml(bytes)?;
    let mut reader = Reader::from_reader(content.as_slice());
    reader.config_mut().expand_empty_elements = true;
    let mut book = BookCount::default();
    loop {
        match reader.read_event().map_err(failed)? {
            Event::Eof => return Ok(book.total),
            event => book.step(&mut reader, &event)?,
        }
    }
}

/// The cells counted so far, and the sheet being read.
#[derive(Default)]
struct BookCount {
    total: u64,
    sheet: Option<SheetCount>,
}

impl BookCount {
    fn step(&mut self, reader: &mut Reader<&[u8]>, event: &Event) -> Result<(), ReadError> {
        match event {
            Event::Start(e) if e.name().as_ref() == "table:table" => {
                self.sheet = Some(SheetCount::default());
            }
            Event::End(e) if e.name().as_ref() == "table:table" => {
                let cells = self.sheet.take().map_or(0, |sheet| sheet.cells());
                self.total = self.total.saturating_add(cells);
            }
            Event::Start(e) if e.name().as_ref() == "table:table-row" => {
                let row = read_row(reader, e)?;
                self.sheet.iter_mut().for_each(|sheet| sheet.add(&row));
            }
            _ => {}
        }
        Ok(())
    }
}

/// The sheets of the ODS in `bytes` shown as tabs: the tables whose style
/// does not hide them (`table:display="false"`).
pub fn ods_visible_sheets(bytes: &[u8]) -> Result<u32, ReadError> {
    let content = content_xml(bytes)?;
    let mut reader = Reader::from_reader(content.as_slice());
    let mut tabs = Tabs::default();
    loop {
        match reader.read_event().map_err(failed)? {
            Event::Start(e) | Event::Empty(e) => tabs.element(&e)?,
            Event::Eof => return Ok(tabs.shown),
            _ => {}
        }
    }
}

/// The table styles that hide a table, the style being read, and the
/// tables shown so far.
#[derive(Default)]
struct Tabs {
    hidden: HashSet<String>,
    style: Option<String>,
    shown: u32,
}

impl Tabs {
    fn element(&mut self, element: &BytesStart) -> Result<(), ReadError> {
        match element.name().as_ref() {
            "style:style" => self.style = attribute(element, "style:name")?,
            "style:table-properties" if is_hidden(element)? => {
                // Taken: a style is hidden once, however often it says so.
                self.hidden.extend(self.style.take());
            }
            "table:table" => {
                let style = attribute(element, "table:style-name")?;
                self.shown += u32::from(!style.is_some_and(|s| self.hidden.contains(&s)));
            }
            _ => {}
        }
        Ok(())
    }
}

fn is_hidden(properties: &BytesStart) -> Result<bool, ReadError> {
    Ok(attribute(properties, "table:display")?.as_deref() == Some("false"))
}

fn attribute(element: &BytesStart, name: &str) -> Result<Option<String>, ReadError> {
    let value = element.try_get_attribute(name).map_err(failed)?;
    Ok(value.map(|a| a.value.into_owned()))
}

/// What a sheet makes `calamine` hold: the cells it reads from each row of
/// the file, and the used area it builds from them (its first and last rows
/// and columns with a value, rows counted with their repetitions).
#[derive(Default)]
struct SheetCount {
    read: u64,
    next_row: u64,
    rows: Option<(u64, u64)>,
    columns: Option<(u64, u64)>,
}

impl SheetCount {
    fn add(&mut self, row: &RowCount) {
        if let Some((first, last)) = row.columns {
            // Each row of the file keeps its cells up to the last value,
            // empty ones before it included, at most `MAX_COLUMNS`.
            self.read = self.read.saturating_add((last + 1).min(MAX_COLUMNS));
            let start = self.next_row;
            let end = start + row.repeats - 1;
            self.rows = Some(self.rows.map_or((start, end), |(top, _)| (top, end)));
            let (left, right) = self.columns.unwrap_or((first, last));
            self.columns = Some((left.min(first), right.max(last)));
        }
        self.next_row += row.repeats;
    }

    fn cells(&self) -> u64 {
        let area = match (self.rows, self.columns) {
            (Some((top, bottom)), Some((left, right))) => (bottom - top + 1) * (right - left + 1),
            _ => 0,
        };
        area.max(self.read)
    }
}

/// A row of the file: how often it repeats, and its first and last columns
/// with a value.
struct RowCount {
    repeats: u64,
    columns: Option<(u64, u64)>,
}

fn read_row(reader: &mut Reader<&[u8]>, start: &BytesStart) -> Result<RowCount, ReadError> {
    let mut row = RowCount {
        repeats: repeat(start, "table:number-rows-repeated")?,
        columns: None,
    };
    let mut column = 0u64;
    loop {
        match reader.read_event().map_err(failed)? {
            Event::Start(e) if is_cell(&e) => {
                column = row.add_cell(&e, column)?;
                reader.read_to_end(e.name()).map_err(failed)?;
            }
            Event::End(e) if e.name().as_ref() == "table:table-row" => return Ok(row),
            Event::Eof => return Err(failed("content.xml ends inside a row")),
            _ => {}
        }
    }
}

impl RowCount {
    /// Counts the `cell` that starts at `column`; the column after it.
    fn add_cell(&mut self, cell: &BytesStart, column: u64) -> Result<u64, ReadError> {
        let count = repeat(cell, "table:number-columns-repeated")?;
        if has_value(cell) {
            let first = self.columns.map_or(column, |(first, _)| first);
            self.columns = Some((first, column + count - 1));
        }
        Ok(column + count)
    }
}

fn is_cell(element: &BytesStart) -> bool {
    let name = element.name();
    name.as_ref() == "table:table-cell" || name.as_ref() == "table:covered-table-cell"
}

/// The columns `calamine` keeps in a row of an ODS.
const MAX_COLUMNS: u64 = 16_384;

/// The attributes that give a cell a value for `calamine`.
const VALUE_ATTRIBUTES: [&str; 7] = [
    "office:value-type",
    "office:value",
    "office:string-value",
    "office:date-value",
    "office:time-value",
    "office:boolean-value",
    "table:formula",
];

fn has_value(cell: &BytesStart) -> bool {
    cell.attributes()
        .flatten()
        .any(|a| VALUE_ATTRIBUTES.contains(&a.key.as_ref()))
}

/// The repetition `name` of `element`, 1 when absent.
fn repeat(element: &BytesStart, name: &str) -> Result<u64, ReadError> {
    let Some(value) = element.try_get_attribute(name).map_err(failed)? else {
        return Ok(1);
    };
    value
        .value
        .trim()
        .parse::<u64>()
        .map(|n| n.max(1))
        .map_err(failed)
}

/// The `content.xml` of the ODS `bytes`, already checked against the
/// inflated size limit.
fn content_xml(bytes: &[u8]) -> Result<Vec<u8>, ReadError> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(failed)?;
    let mut entry = zip.by_name("content.xml").map_err(failed)?;
    let mut content = Vec::new();
    entry.read_to_end(&mut content).map_err(failed)?;
    Ok(content)
}

fn failed(error: impl std::fmt::Display) -> ReadError {
    ReadError::Failed(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_hidden_many_times_is_kept_once() {
        let mut tabs = Tabs::default();
        let style = BytesStart::from_content(r#"style:style style:name="ta1""#, 11);
        let hidden = r#"style:table-properties table:display="false""#;
        let hidden = BytesStart::from_content(hidden, 22);

        for _ in 0..2 {
            tabs.element(&style).unwrap();
            (0..50).for_each(|_| tabs.element(&hidden).unwrap());
        }

        assert_eq!(tabs.hidden.len(), 1);
    }
}
