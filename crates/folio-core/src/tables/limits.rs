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
    /// Bytes of cell text a conversion of a workbook to CSV reads and
    /// writes at most (spec 08, "XLSX → CSV").
    pub max_csv_bytes: u64,
    /// Cells one request gives at most: a wide table gets fewer rows.
    pub max_chunk_cells: u32,
}

impl TableLimits {
    /// The rows one request gives out of `count` asked, for a table
    /// `width` columns wide: at most `max_rows`, and at most
    /// `max_chunk_cells` cells, but always one row (spec 12).
    pub fn chunk_rows(&self, count: u32, width: u32) -> u32 {
        let by_cells = (self.max_chunk_cells / width.max(1)).max(1);
        count.min(self.max_rows).min(by_cells)
    }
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
            max_csv_bytes: 512 * 1024 * 1024,
            max_chunk_cells: 100_000,
        }
    }
}
