//! The sparse index of a table: the byte where every `index_step`-th record
//! starts, found by one pass over the file (spec 12, "Leitura em pedaços").

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use super::TableLimits;
use super::rows::{Layout, RowReader};

/// What the counting pass has found so far.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Index {
    /// `anchors[i]` is the byte where record `i * index_step` starts.
    pub anchors: Vec<u64>,
    /// Records counted, the header record included.
    pub records: u64,
    /// The pass reached the end of the file, or stopped at a failure.
    pub complete: bool,
    /// The record number after which the reading failed.
    pub failed_after: Option<u64>,
}

/// Walks the records from byte `start`, publishing what it finds in `shared`
/// until the end, a failure or `cancel`.
pub fn count(
    path: &Path,
    layout: Layout,
    start: u64,
    limits: TableLimits,
    cancel: &AtomicBool,
    shared: &Mutex<Index>,
) {
    let Ok(mut reader) = RowReader::open(path, layout, start, limits) else {
        return;
    };
    let mut index = Index::default();
    while !cancel.load(Ordering::Relaxed) {
        if !step(&mut reader, &mut index, limits.index_step) {
            index.complete = true;
            break;
        }
        if index.records % PUBLISH_EVERY == 0 {
            publish(shared, &index);
        }
    }
    publish(shared, &index);
}

/// Records between two publications of the progress.
const PUBLISH_EVERY: u64 = 1_024;

/// Copies the progress into `shared`, appending only the anchors it lacks:
/// copying the whole index each time would grow with the square of the file.
fn publish(shared: &Mutex<Index>, index: &Index) {
    let mut shared = shared.lock().unwrap_or_else(PoisonError::into_inner);
    let known = shared.anchors.len();
    shared.anchors.extend_from_slice(&index.anchors[known..]);
    shared.records = index.records;
    shared.complete = index.complete;
    shared.failed_after = index.failed_after;
}

/// Reads one record into `index`; `false` at the end or at a failure.
fn step(reader: &mut RowReader, index: &mut Index, index_step: u64) -> bool {
    let offset = reader.offset();
    match reader.next_row() {
        Ok(Some(_)) => index.record(offset, index_step),
        Ok(None) => return false,
        Err(_) => index.failed_after = Some(index.records),
    }
    index.failed_after.is_none()
}

impl Index {
    /// Counts a record that starts at `offset`.
    fn record(&mut self, offset: u64, index_step: u64) {
        if self.records.is_multiple_of(index_step) {
            self.anchors.push(offset);
        }
        self.records += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tables::{TableEncoding, TableSeparator};

    fn counted(content: &[u8], limits: TableLimits) -> Index {
        counted_while(content, limits, &AtomicBool::new(false))
    }

    fn counted_while(content: &[u8], limits: TableLimits, cancel: &AtomicBool) -> Index {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        std::fs::write(&path, content).unwrap();
        let layout = Layout {
            encoding: TableEncoding::Utf8,
            separator: TableSeparator::Comma,
            columns: 0,
        };
        let shared = Mutex::new(Index::default());
        count(&path, layout, 0, limits, cancel, &shared);
        shared.into_inner().unwrap()
    }

    #[test]
    fn counting_records_ignores_newlines_inside_quotes() {
        let index = counted(b"a,\"x\ny\"\nb,c\n", TableLimits::default());

        assert_eq!(index.records, 2);
    }

    fn every(index_step: u64) -> TableLimits {
        TableLimits {
            index_step,
            ..TableLimits::default()
        }
    }

    #[test]
    fn index_records_offset_every_step_records() {
        let index = counted(
            b"a
b
c
d
e
",
            every(2),
        );

        assert_eq!(index.anchors, vec![0, 4, 8]);
    }

    #[test]
    fn index_of_empty_file_is_complete_with_zero_records() {
        let index = counted(b"", TableLimits::default());

        assert_eq!(
            index,
            Index {
                complete: true,
                ..Index::default()
            }
        );
    }

    #[test]
    fn final_line_without_trailing_newline_counts() {
        let index = counted(b"a\nb", TableLimits::default());

        assert_eq!(index.records, 2);
    }

    #[test]
    fn oversized_record_stops_the_count_after_the_records_before_it() {
        let limits = TableLimits {
            max_record_bytes: 100,
            ..TableLimits::default()
        };
        let content = [b"a,b\n\"".as_slice(), &[b'z'; 300]].concat();

        let index = counted(&content, limits);

        assert_eq!(
            (index.records, index.failed_after, index.complete),
            (1, Some(1), true)
        );
    }

    #[test]
    fn cancelled_count_stops_without_completing() {
        let cancel = AtomicBool::new(true);

        let index = counted_while(b"a\nb\nc\n", TableLimits::default(), &cancel);

        assert_eq!((index.records, index.complete), (0, false));
    }
}
