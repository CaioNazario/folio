//! Where the sheet of an XLSX is, and the cell format of each of its cells
//! (spec 12, "Aparência (XLSX)").

use std::collections::{BTreeMap, HashMap};
use std::io::BufRead;

use quick_xml::events::BytesStart;

use super::xlsx_layout::Layout;
use super::xlsx_xml::{Broken, Visitor, attribute, walk};

/// The relationship of the `number`th sheet of `workbook`, from 1.
pub fn sheet_id(workbook: impl BufRead, number: u32) -> Option<String> {
    let mut sheets = SheetIds::default();
    walk(workbook, &mut sheets).ok()?;
    let index = usize::try_from(number).ok()?.checked_sub(1)?;
    sheets.ids.into_iter().nth(index)
}

/// The target of the relationship `id` among those of `rels`.
pub fn target_of(rels: impl BufRead, id: &str) -> Option<String> {
    targets_of(rels)?.remove(id)
}

/// The target of each relationship of `rels`, by its id.
pub fn targets_of(rels: impl BufRead) -> Option<HashMap<String, String>> {
    let mut targets = Targets::default();
    walk(rels, &mut targets).ok()?;
    Some(targets.by_id)
}

#[derive(Default)]
struct SheetIds {
    ids: Vec<String>,
}

impl Visitor for SheetIds {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        if element.local_name().as_ref() == "sheet" {
            self.ids.push(attribute(element, "id").unwrap_or_default());
        }
        Ok(())
    }

    fn close(&mut self, _: &str) {}
}

#[derive(Default)]
struct Targets {
    by_id: HashMap<String, String>,
}

impl Visitor for Targets {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        if element.local_name().as_ref() == "Relationship" {
            let id = attribute(element, "Id").unwrap_or_default();
            self.by_id
                .insert(id, attribute(element, "Target").unwrap_or_default());
        }
        Ok(())
    }

    fn close(&mut self, _: &str) {}
}

/// The cell format of the cells with a value, by row and column from 0.
pub type CellFormats = BTreeMap<(u32, u32), u32>;

/// The cell formats and
/// the layout of the columns.
pub fn read_sheet(sheet: impl BufRead) -> Result<(CellFormats, Layout), Broken> {
    let mut parts = (Cells::default(), Layout::default());
    walk(sheet, &mut parts)?;
    Ok((parts.0.formats, parts.1))
}

#[derive(Default)]
struct Cells {
    at: Option<(u32, u32)>,
    format: Option<u32>,
    valued: bool,
    formats: BTreeMap<(u32, u32), u32>,
}

impl Visitor for Cells {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        match element.local_name().as_ref() {
            "c" => self.open_cell(element),
            "v" | "is" => self.valued = true,
            _ => {}
        }
        Ok(())
    }

    fn close(&mut self, name: &str) {
        if name != "c" || !self.valued {
            return;
        }
        if let (Some(at), Some(format)) = (self.at, self.format) {
            self.formats.insert(at, format);
        }
    }
}

impl Cells {
    fn open_cell(&mut self, element: &BytesStart) {
        let reference = attribute(element, "r");
        self.at = reference.and_then(|r| position_of(&r));
        self.format = attribute(element, "s").and_then(|s| s.parse().ok());
        self.valued = false;
    }
}

/// The row and column, from 0, of the reference `B3`.
pub fn position_of(reference: &str) -> Option<(u32, u32)> {
    let split = reference.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = reference.split_at(split);
    let column = letters.bytes().try_fold(0u32, |n, c| {
        let letter = u32::from(c.to_ascii_uppercase().checked_sub(b'A')?) + 1;
        n.checked_mul(26)?.checked_add(letter)
    })?;
    Some((
        digits.parse::<u32>().ok()?.checked_sub(1)?,
        column.checked_sub(1)?,
    ))
}
