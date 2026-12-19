//! The Excel tables of an XLSX sheet: where their parts are, and the rows
//! that head them (spec 12, "Aparência (XLSX)").

use std::io::BufRead;

use quick_xml::events::BytesStart;

use super::xlsx_sheet::position_of;
use super::xlsx_xml::{Broken, Visitor, attribute, walk};

/// The part of the relationships of the sheet at `sheet`.
pub fn rels_of(sheet: &str) -> String {
    let (folder, file) = sheet.rsplit_once('/').unwrap_or(("", sheet));
    format!("{folder}/_rels/{file}.rels")
}

/// The path in the package of `target`, a target of the sheet at `sheet`.
pub fn path_of(sheet: &str, target: &str) -> String {
    if let Some(absolute) = target.strip_prefix('/') {
        return absolute.to_string();
    }
    let mut path: Vec<&str> = sheet.split('/').collect();
    path.pop();
    for step in target.split('/') {
        match step {
            ".." => {
                path.pop();
            }
            "." => {}
            name => path.push(name),
        }
    }
    path.join("/")
}

/// The rows, from 1, that are the header of the table in `part`; an error
/// when its `ref` cannot be read, so it is not a table.
pub fn header_rows(part: impl BufRead) -> Result<Vec<u32>, Broken> {
    let mut table = Table::default();
    walk(part, &mut table)?;
    Ok(table.rows)
}

#[derive(Default)]
struct Table {
    rows: Vec<u32>,
}

impl Visitor for Table {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        if element.local_name().as_ref() == "table" {
            self.rows.extend(header_of(element).ok_or(Broken)?);
        }
        Ok(())
    }

    fn close(&mut self, _: &str) {}
}

/// The most header rows kept for a table.
const MAX_HEADER_ROWS: u32 = 16;

/// The rows, from 1, that head the table: `headerRowCount` of them (one
/// when it is not told, at most `MAX_HEADER_ROWS`) from the first row of
/// its `ref`, no further than the table goes.
fn header_of(element: &BytesStart) -> Option<std::ops::Range<u32>> {
    let reference = attribute(element, "ref")?.replace('$', "");
    let (start, end) = reference
        .split_once(':')
        .unwrap_or((&reference, &reference));
    let (first, last) = (row_of(start)?, row_of(end)?);
    let count: u32 = attribute(element, "headerRowCount").map_or(Some(1), |n| n.parse().ok())?;
    let count = count.min(MAX_HEADER_ROWS);
    Some(first..first.saturating_add(count).min(last.saturating_add(1)))
}

/// The row, from 1, of the reference `B3`.
fn row_of(reference: &str) -> Option<u32> {
    Some(position_of(reference)?.0 + 1)
}
