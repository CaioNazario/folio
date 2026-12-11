//! The sizes the table reader works with. They are values so that tests can
//! make them small.

/// Sizes of the reading of a table (spec 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableLimits {
    /// Rows between two entries of the sparse index.
    pub index_step: u64,
    /// The most rows one `table_rows` request gives.
    pub max_rows: u32,
    /// Bytes of a field kept; the rest is cut.
    pub max_field_bytes: usize,
    /// Bytes of a record above which the reading fails.
    pub max_record_bytes: u64,
    /// Bytes at the start of the file that decide encoding, separator and header.
    pub probe_bytes: usize,
    /// Bytes of a spreadsheet file, and of its package once inflated.
    pub max_package_bytes: u64,
    /// Cells a spreadsheet sheet may hold (spec 12, "Limites").
    pub max_sheet_cells: u32,
}

impl Default for TableLimits {
    fn default() -> Self {
        Self {
            index_step: 1_000,
            max_rows: 500,
            max_field_bytes: 32 * 1024,
            max_record_bytes: 16 * 1024 * 1024,
            probe_bytes: 64 * 1024,
            max_package_bytes: crate::size_limit::MAX_DOCUMENT_BYTES,
            max_sheet_cells: 5_000_000,
        }
    }
}
