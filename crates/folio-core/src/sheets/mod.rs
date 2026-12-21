//! Spreadsheets, XLSX and ODS, read with `calamine` (spec 12, "Planilhas").

mod cells;
mod commands;
mod grid;
mod look;
mod metadata;
mod ods_count;
mod session;
mod settings;
mod workbook;
mod xlsx_bags;
mod xlsx_layout;
mod xlsx_look;
mod xlsx_package;
mod xlsx_plain;
mod xlsx_sheet;
mod xlsx_styles;
mod xlsx_tables;
mod xlsx_xml;

#[cfg(test)]
#[path = "commands_tests.rs"]
mod commands_tests;

#[cfg(test)]
mod layout_tests;

#[cfg(test)]
mod package_tests;

#[cfg(test)]
mod styles_tests;

#[cfg(test)]
mod table_header_tests;

#[cfg(test)]
pub(crate) mod test_books;

pub(crate) use cells::iso_duration;
pub(crate) use commands::is_spreadsheet;
pub use grid::Grid;
pub use look::{CellAlign, CellStyle, SheetLook};
pub(crate) use metadata::read_sheet_metadata;
pub(crate) use session::SheetSession;
pub use workbook::{RawCells, Workbook};

/// A visible sheet of a workbook: its number among all the sheets of the
/// workbook, from 1, and its name.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct SheetInfo {
    pub number: u32,
    pub name: String,
}
