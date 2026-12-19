//! What crosses the bridge about a table (spec 12, "Commands").

use super::{CellKind, TableCell, TableEncoding, TableSeparator};
use crate::recents::ReadingPosition;
use crate::sheets::{SheetInfo, SheetLook};

/// A run of data rows, and how far the counting got.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TableRows {
    pub rows: Vec<Vec<TableCell>>,
    /// Data rows the counting has found so far.
    pub counted: u32,
    /// The counting reached the end of the file.
    pub complete: bool,
    /// The data row after which the reading failed, if it did.
    pub failed_after_row: Option<u32>,
}

/// An open table: how it was read, its columns and its first rows.
#[derive(Debug, Clone, PartialEq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TableInfo {
    /// How a CSV was decoded; a spreadsheet has none.
    pub encoding: Option<TableEncoding>,
    /// The separator of a CSV; a spreadsheet has none.
    pub separator: Option<TableSeparator>,
    pub has_header: bool,
    /// The header choice came from the guess, not from the user.
    pub header_guessed: bool,
    pub columns: Vec<String>,
    pub rows: TableRows,
    pub position: Option<ReadingPosition>,
    /// The visible sheets of a spreadsheet, in order; a CSV has none.
    pub sheets: Option<Vec<SheetInfo>>,
    /// The sheet of a spreadsheet the rows come from.
    pub sheet: Option<u32>,
    /// The cell limit, when the sheet is above it: it has no columns nor
    /// rows, and the other sheets still open (spec 12, "Limites").
    pub sheet_too_large: Option<u32>,
    /// The look of the cells of an XLSX sheet; a CSV, an ODS and an XLSX
    /// without styles have none.
    pub sheet_look: Option<SheetLook>,
    /// One entry per column of the grid when the fixed header of an XLSX
    /// sheet has a styled cell: the metadata of that cell, none for a cell
    /// without style. The text stays in `columns`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub header_cell_metadata: Option<Vec<Option<HeaderCellMetadata>>>,
}

/// What a styled cell of the fixed header of an XLSX sheet carries besides
/// its text, which is in `columns`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HeaderCellMetadata {
    pub kind: CellKind,
    pub truncated: bool,
    /// The look of the cell, as an index into the styles of the sheet.
    pub style: u32,
}
