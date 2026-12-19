//! The Excel tables of an XLSX sheet: where their parts are, and the rows
//! that head them (spec 12, "Aparência (XLSX)").

use std::io::{BufRead, Read, Seek};

use quick_xml::escape::unescape;
use quick_xml::events::BytesStart;

use super::xlsx_package::{Package, folder_of, path_of};
use super::xlsx_xml::{Broken, Visitor, attribute, walk};

/// The part of the relationships of the sheet at `sheet`.
pub fn rels_of(sheet: &str) -> String {
    let folder = folder_of(sheet);
    format!("{folder}_rels/{}.rels", &sheet[folder.len()..])
}

/// Resolve the conventional table target, with a sheet-relative lookup for
/// packages that store the part alongside the worksheet.
pub fn table_part_index<R: Read + Seek>(
    package: &Package<R>,
    sheet: &str,
    target: &str,
) -> Option<usize> {
    let target = unescape(target).ok()?;
    let path = match target.strip_prefix("../") {
        Some(relative) => {
            let parent = sheet
                .rsplit_once('/')
                .map_or("", |(folder, _)| folder_of(folder));
            format!("{parent}{relative}")
        }
        None => target.strip_prefix('/').unwrap_or(&target).to_string(),
    };
    package
        .index(&path)
        .or_else(|| package.index(&path_of(sheet, &target)))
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
    let split = reference.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = reference.split_at(split);
    let column = letters.bytes().try_fold(0u32, |n, c| {
        let letter = u32::from(c.to_ascii_uppercase().checked_sub(b'A')?) + 1;
        let n = n * 26 + letter;
        (letter <= 26 && n <= 16_384).then_some(n)
    })?;
    let row: u32 = digits.parse().ok()?;
    (column > 0 && (1..=1_048_576).contains(&row)).then_some(row)
}
