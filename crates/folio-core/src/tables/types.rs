//! What crosses the bridge about a table (spec 12, "Commands").

use super::{TableCell, TableEncoding, TableSeparator};
use crate::recents::ReadingPosition;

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
    pub encoding: TableEncoding,
    pub separator: TableSeparator,
    pub has_header: bool,
    /// The header choice came from the guess, not from the user.
    pub header_guessed: bool,
    pub columns: Vec<String>,
    pub rows: TableRows,
    pub position: Option<ReadingPosition>,
}
