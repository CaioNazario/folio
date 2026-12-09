//! A run of records read from the middle of a table, starting at the nearest
//! anchor of the sparse index (spec 12, "Leitura em pedaços").

use std::io;
use std::path::Path;

use super::TableLimits;
use super::rows::{Layout, RowError, RowReader, TableCell};

/// The records of a request, and where the reading failed, if it did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Chunk {
    pub rows: Vec<Vec<TableCell>>,
    /// The record number after which the reading failed.
    pub failed_after: Option<u64>,
}

/// Where the records start and what is known of the file.
#[derive(Debug, Clone, Copy)]
pub struct Anchors<'a> {
    /// The byte where record 0 starts.
    pub first: u64,
    /// The sparse index: the byte of record `i * index_step` is `list[i]`.
    pub list: &'a [u64],
}

/// The byte and number of the last record at or before `start` that is known.
fn nearest_anchor(anchors: Anchors<'_>, start: u64, index_step: u64) -> (u64, u64) {
    let last = anchors.list.len().saturating_sub(1) as u64;
    let slot = (start / index_step).min(last);
    match anchors.list.get(slot as usize) {
        Some(&offset) => (offset, slot * index_step),
        None => (anchors.first, 0),
    }
}

/// `count` records from record number `start` on.
pub fn read(
    path: &Path,
    layout: Layout,
    anchors: Anchors<'_>,
    start: u64,
    count: u64,
    limits: TableLimits,
) -> io::Result<Chunk> {
    let (offset, mut record) = nearest_anchor(anchors, start, limits.index_step);
    let mut reader = RowReader::open(path, layout, offset, limits)?;
    let mut chunk = Chunk::default();
    while record < start + count {
        match reader.next_row() {
            Ok(Some(row)) if record >= start => chunk.rows.push(row),
            Ok(Some(_)) => {}
            Ok(None) => break,
            Err(RowError::Io(error)) => return Err(error),
            Err(RowError::RecordTooLarge) => {
                chunk.failed_after = Some(record);
                break;
            }
        }
        record += 1;
    }
    Ok(chunk)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tables::index::{Index, count};
    use crate::tables::{TableEncoding, TableSeparator};
    use std::sync::Mutex;
    use std::sync::atomic::AtomicBool;

    fn layout() -> Layout {
        Layout {
            encoding: TableEncoding::Utf8,
            separator: TableSeparator::Comma,
            columns: 0,
        }
    }

    fn every(index_step: u64) -> TableLimits {
        TableLimits {
            index_step,
            ..TableLimits::default()
        }
    }

    /// A file of `lines` records `r0,x`, `r1,x`... and its sparse index.
    fn numbered(
        lines: usize,
        limits: TableLimits,
    ) -> (tempfile::TempDir, std::path::PathBuf, Index) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        let content: String = (0..lines).map(|i| format!("r{i},x\n")).collect();
        std::fs::write(&path, content).unwrap();
        let shared = Mutex::new(Index::default());
        count(&path, layout(), 0, limits, &AtomicBool::new(false), &shared);
        (dir, path, shared.into_inner().unwrap())
    }

    fn firsts(chunk: &Chunk) -> Vec<&str> {
        chunk.rows.iter().map(|row| row[0].text.as_str()).collect()
    }

    #[test]
    fn rows_from_the_middle_match_a_sequential_read() {
        let limits = every(7);
        let (_dir, path, index) = numbered(50, limits);
        let anchors = Anchors {
            first: 0,
            list: &index.anchors,
        };

        let chunk = read(&path, layout(), anchors, 23, 5, limits).unwrap();

        assert_eq!(firsts(&chunk), ["r23", "r24", "r25", "r26", "r27"]);
    }

    #[test]
    fn range_starts_at_the_nearest_anchor_before_it() {
        let limits = every(2);
        let (_dir, path, index) = numbered(10, limits);
        // The anchor of record 0 is a lie: reading from it would find nothing.
        let list = [99_999, index.anchors[1], index.anchors[2]];
        let anchors = Anchors {
            first: 99_999,
            list: &list,
        };

        let chunk = read(&path, layout(), anchors, 5, 1, limits).unwrap();

        assert_eq!(firsts(&chunk), ["r5"]);
    }

    #[test]
    fn range_past_what_was_counted_reads_on_from_the_last_anchor() {
        let limits = every(2);
        let (_dir, path, index) = numbered(10, limits);
        let anchors = Anchors {
            first: 0,
            list: &index.anchors[..2],
        };

        let chunk = read(&path, layout(), anchors, 7, 2, limits).unwrap();

        assert_eq!(firsts(&chunk), ["r7", "r8"]);
    }

    #[test]
    fn range_past_the_end_returns_fewer_rows() {
        let limits = every(3);
        let (_dir, path, index) = numbered(5, limits);
        let anchors = Anchors {
            first: 0,
            list: &index.anchors,
        };

        let chunk = read(&path, layout(), anchors, 3, 10, limits).unwrap();

        assert_eq!(firsts(&chunk), ["r3", "r4"]);
    }

    #[test]
    fn range_starting_beyond_the_end_is_empty() {
        let limits = every(3);
        let (_dir, path, index) = numbered(5, limits);
        let anchors = Anchors {
            first: 0,
            list: &index.anchors,
        };

        let chunk = read(&path, layout(), anchors, 40, 5, limits).unwrap();

        assert_eq!(chunk, Chunk::default());
    }

    #[test]
    fn asking_for_zero_rows_returns_none() {
        let limits = every(3);
        let (_dir, path, index) = numbered(5, limits);
        let anchors = Anchors {
            first: 0,
            list: &index.anchors,
        };

        let chunk = read(&path, layout(), anchors, 2, 0, limits).unwrap();

        assert_eq!(chunk, Chunk::default());
    }

    #[test]
    fn quoted_multiline_record_spanning_an_anchor_is_one_row() {
        let limits = every(1);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        std::fs::write(&path, "a\n\"b\nc\"\nd\n").unwrap();
        let shared = Mutex::new(Index::default());
        count(&path, layout(), 0, limits, &AtomicBool::new(false), &shared);
        let index = shared.into_inner().unwrap();
        let anchors = Anchors {
            first: 0,
            list: &index.anchors,
        };

        let chunk = read(&path, layout(), anchors, 1, 2, limits).unwrap();

        assert_eq!(firsts(&chunk), ["b\nc", "d"]);
    }

    #[test]
    fn oversized_record_gives_the_rows_before_it_and_its_number() {
        let limits = TableLimits {
            max_record_bytes: 100,
            ..every(2)
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        std::fs::write(&path, [b"a\nb\n\"".as_slice(), &[b'z'; 300]].concat()).unwrap();
        let anchors = Anchors {
            first: 0,
            list: &[],
        };

        let chunk = read(&path, layout(), anchors, 0, 5, limits).unwrap();

        assert_eq!(
            (firsts(&chunk), chunk.failed_after),
            (vec!["a", "b"], Some(2))
        );
    }
}
