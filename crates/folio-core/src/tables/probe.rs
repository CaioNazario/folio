//! What the start of a table says about it: encoding, separator, columns and
//! whether the first row is a header (spec 12, "Leitura em pedaços").

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use super::TableEncoding;
use super::TableLimits;
use super::TableSeparator;
use super::encoding::{decode, detect};
use super::rows::{Layout, RowReader};
use super::separator;

/// Records looked at to know the number of columns.
const PROBE_ROWS: usize = 50;

/// The facts read from the first bytes of a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub encoding: TableEncoding,
    /// Bytes of the mark that starts the file; the first record follows.
    pub first_record: u64,
    pub separator: TableSeparator,
    pub columns: usize,
    pub first_row: Vec<String>,
}

impl Probe {
    /// How the records of the table are read.
    pub fn layout(&self) -> Layout {
        Layout {
            encoding: self.encoding,
            separator: self.separator,
            columns: self.columns,
        }
    }
}

/// Reads the start of the table at `path`; `tsv` fixes the tab separator.
pub fn probe(path: &Path, tsv: bool, limits: TableLimits) -> io::Result<Probe> {
    let mut head = Vec::new();
    File::open(path)?
        .take(limits.probe_bytes as u64)
        .read_to_end(&mut head)?;
    let (encoding, bom) = detect(&head);
    let separator = separator::detect(&decode(encoding, &head[bom..]), tsv);
    let first_record = bom as u64;
    let layout = Layout {
        encoding,
        separator,
        columns: 0,
    };
    let rows = first_rows(path, layout, first_record, limits)?;
    Ok(Probe {
        encoding,
        first_record,
        separator,
        columns: rows.iter().map(Vec::len).max().unwrap_or(1).max(1),
        first_row: rows.into_iter().next().unwrap_or_default(),
    })
}

fn first_rows(
    path: &Path,
    layout: Layout,
    start: u64,
    limits: TableLimits,
) -> io::Result<Vec<Vec<String>>> {
    let mut reader = RowReader::open(path, layout, start, limits)?;
    let mut rows = Vec::new();
    while rows.len() < PROBE_ROWS && reader.offset() < start + limits.probe_bytes as u64 {
        match reader.next_row() {
            Ok(Some(row)) => rows.push(row.into_iter().map(|cell| cell.text).collect()),
            _ => break,
        }
    }
    Ok(rows)
}
