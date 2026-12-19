//! What crosses the bridge about the look of a sheet (spec 12, "Aparência
//! (XLSX)").

/// How a cell looks, apart from its colors.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CellStyle {
    pub bold: bool,
    pub italic: bool,
    /// The size of the font over the size of the default font of the file;
    /// none when they are the same.
    pub size: Option<f32>,
    pub align: Option<CellAlign>,
    /// The cell shows its boolean as a check box.
    pub checkbox: bool,
}

/// The horizontal alignment of a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub enum CellAlign {
    Left,
    Center,
    Right,
}

/// The look of a loaded sheet: what its cells point to by `style`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SheetLook {
    /// The distinct styles of the sheet.
    pub styles: Vec<CellStyle>,
    /// The width of each column, in characters of the default font; none
    /// for a column the file gives no width.
    pub widths: Vec<Option<f32>>,
    /// The width of the columns that have none, in characters.
    pub default_width: Option<f32>,
    /// The rows of the sheet, from 1, that are the header of an Excel
    /// table, once each and in order.
    pub header_rows: Vec<u32>,
}
