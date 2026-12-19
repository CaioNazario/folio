//! Where the sheet and related parts of an XLSX are
//! (spec 12, "Aparência (XLSX)").

use std::collections::HashMap;
use std::io::BufRead;

use quick_xml::events::BytesStart;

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
