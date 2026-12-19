//! The widths of the columns of an XLSX sheet (spec 12, "Aparência (XLSX)").

use quick_xml::events::BytesStart;

use super::xlsx_xml::{Broken, Visitor, attribute};

/// The most `<col>` kept: Excel has no more columns than this.
const MAX_COLS: usize = 16_384;

/// The widest a column is, in characters (Excel's own limit).
const MAX_WIDTH: f32 = 255.0;

/// The most `<tablePart>` kept.
const MAX_TABLES: usize = 1_000;

/// A run of columns, from 1, with the same width in characters.
pub type ColumnRun = (u32, u32, f32);

/// What the sheet says about its columns.
#[derive(Debug, Default)]
pub struct Layout {
    pub runs: Vec<ColumnRun>,
    pub default_width: Option<f32>,
    /// The relationship ids of the tables of the sheet.
    pub table_ids: Vec<String>,
}

impl Visitor for Layout {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        match element.local_name().as_ref() {
            "col" if self.runs.len() < MAX_COLS => self.runs.extend(run_of(element)),
            "tablePart" if self.table_ids.len() < MAX_TABLES => {
                self.table_ids.extend(attribute(element, "id"));
            }
            "sheetFormatPr" => self.default_width = default_width_of(element),
            _ => {}
        }
        Ok(())
    }

    fn close(&mut self, _: &str) {}
}

/// The run `<col min max width>` gives.
fn run_of(element: &BytesStart) -> Option<ColumnRun> {
    let number = |name| attribute(element, name)?.parse().ok();
    Some((number("min")?, number("max")?, width_of(element, "width")?))
}

/// The width in characters in the attribute `name`: finite, from 0 to the
/// 255 Excel allows; any other is taken as missing.
fn width_of(element: &BytesStart, name: &str) -> Option<f32> {
    let width: f32 = attribute(element, name)?.parse().ok()?;
    (0.0..=MAX_WIDTH).contains(&width).then_some(width)
}

/// The `defaultColWidth` of `<sheetFormatPr>`.
fn default_width_of(element: &BytesStart) -> Option<f32> {
    width_of(element, "defaultColWidth")
}
