//! Records of a table, read from a file region by the CSV parser (spec 12).

use std::fs::File;
use std::io::{self, Seek, SeekFrom};
use std::path::Path;

use super::encoding::decode;
use super::feed::Feed;
use super::{TableEncoding, TableLimits, TableSeparator};

/// One field: its text, and whether it was cut at the size limit.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TableCell {
    pub text: String,
    pub truncated: bool,
    pub kind: CellKind,
    /// The look of the cell, as an index into the styles of the sheet; a
    /// cell with the default look has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub style: Option<u32>,
}

impl TableCell {
    /// A cell of `kind` holding `text`, cut at `max_bytes` on a character
    /// boundary.
    pub fn cut(mut text: String, kind: CellKind, max_bytes: usize) -> Self {
        let truncated = text.len() > max_bytes;
        if truncated {
            let mut end = max_bytes;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            text.truncate(end);
        }
        Self {
            text,
            truncated,
            kind,
            style: None,
        }
    }
}

impl Default for TableCell {
    /// An empty text cell.
    fn default() -> Self {
        Self {
            text: String::new(),
            truncated: false,
            kind: CellKind::Text,
            style: None,
        }
    }
}

/// What a cell holds. A CSV field is always text; a spreadsheet cell keeps
/// its type, and the text is its raw value (spec 12, "Valores das células").
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub enum CellKind {
    Text,
    /// The number as written by Rust (`1234.5`).
    Number,
    /// Local date and time, ISO 8601 (`2026-03-18T21:30:00`).
    Date,
    /// `true` or `false`.
    Boolean,
    /// The error code (`#DIV/0!`).
    Error,
}

/// Why a record could not be read.
#[derive(Debug)]
pub enum RowError {
    /// The record is above the size limit, usually an unclosed quote.
    RecordTooLarge,
    Io(io::Error),
}

fn row_error(error: csv::Error) -> RowError {
    match error.into_kind() {
        csv::ErrorKind::Io(e) if Feed::is_record_too_large(&e) => RowError::RecordTooLarge,
        csv::ErrorKind::Io(e) => RowError::Io(e),
        other => RowError::Io(io::Error::other(format!("{other:?}"))),
    }
}

/// How the bytes of a table are read.
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub encoding: TableEncoding,
    pub separator: TableSeparator,
    /// Fields every record has at least; a shorter one is padded.
    pub columns: usize,
}

/// Reads the records of a file, one at a time, from a given byte.
pub struct RowReader {
    csv: csv::Reader<Feed>,
    encoding: TableEncoding,
    columns: usize,
    max_field_bytes: usize,
}

impl RowReader {
    /// Starts at byte `start` of the file, which begins a record.
    pub fn open(path: &Path, layout: Layout, start: u64, limits: TableLimits) -> io::Result<Self> {
        let mut file = File::open(path)?;
        file.seek(SeekFrom::Start(start))?;
        let csv = csv::ReaderBuilder::new()
            .has_headers(false)
            .flexible(true)
            .delimiter(layout.separator.character() as u8)
            .from_reader(Feed::new(
                file,
                start,
                layout.encoding,
                limits.max_record_bytes,
            ));
        Ok(Self {
            csv,
            encoding: layout.encoding,
            columns: layout.columns,
            max_field_bytes: limits.max_field_bytes,
        })
    }

    /// The byte of the file where the next record starts.
    pub fn offset(&self) -> u64 {
        self.csv.get_ref().file_offset(self.csv.position().byte())
    }

    /// The next record, or `None` at the end.
    pub fn next_row(&mut self) -> Result<Option<Vec<TableCell>>, RowError> {
        let mut record = csv::ByteRecord::new();
        match self.csv.read_byte_record(&mut record) {
            Ok(false) => Ok(None),
            Ok(true) => Ok(Some(self.finish(&record))),
            Err(e) => Err(row_error(e)),
        }
    }

    fn finish(&mut self, record: &csv::ByteRecord) -> Vec<TableCell> {
        let position = self.csv.position().byte();
        self.csv.get_mut().record_ended_at(position);
        self.cells(record)
    }

    fn cell(&self, field: &[u8]) -> TableCell {
        let text = decode(self.encoding.as_read(), field);
        TableCell::cut(text, CellKind::Text, self.max_field_bytes)
    }

    fn cells(&self, record: &csv::ByteRecord) -> Vec<TableCell> {
        let mut cells: Vec<TableCell> = record.iter().map(|field| self.cell(field)).collect();
        cells.resize(cells.len().max(self.columns), TableCell::default());
        cells
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(content: &[u8]) -> Vec<Vec<String>> {
        texts_with_columns(content, 0)
    }

    fn texts_with_columns(content: &[u8], columns: usize) -> Vec<Vec<String>> {
        let rows = cells_with(content, columns, TableLimits::default());
        let texts = |row: Vec<TableCell>| row.into_iter().map(|cell| cell.text).collect();
        rows.into_iter().map(texts).collect()
    }

    fn cells_with(content: &[u8], columns: usize, limits: TableLimits) -> Vec<Vec<TableCell>> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        std::fs::write(&path, content).unwrap();
        let layout = Layout {
            encoding: TableEncoding::Utf8,
            separator: TableSeparator::Comma,
            columns,
        };
        let mut reader = RowReader::open(&path, layout, 0, limits).unwrap();
        let mut rows = Vec::new();
        while let Some(row) = reader.next_row().unwrap() {
            rows.push(row);
        }
        rows
    }

    #[test]
    fn parses_simple_rows() {
        let rows = texts(b"a,b\n1,2\n");

        assert_eq!(rows, vec![vec!["a", "b"], vec!["1", "2"]]);
    }

    #[test]
    fn quoted_field_keeps_separator() {
        assert_eq!(texts(b"\"a,b\",c\n"), vec![vec!["a,b", "c"]]);
    }

    #[test]
    fn quoted_field_keeps_newline() {
        assert_eq!(
            texts(b"\"a\nb\",c\nd,e\n"),
            vec![vec!["a\nb", "c"], vec!["d", "e"]]
        );
    }

    #[test]
    fn doubled_quote_is_one_quote() {
        assert_eq!(
            texts(b"\"say \"\"hi\"\"\",x\n"),
            vec![vec!["say \"hi\"", "x"]]
        );
    }

    #[test]
    fn crlf_and_lf_both_end_rows() {
        assert_eq!(
            texts(b"a,b\r\nc,d\ne,f\r\n"),
            vec![vec!["a", "b"], vec!["c", "d"], vec!["e", "f"]]
        );
    }

    #[test]
    fn blank_line_is_ignored() {
        assert_eq!(texts(b"a,b\n\nc,d\n"), vec![vec!["a", "b"], vec!["c", "d"]]);
    }

    #[test]
    fn short_row_is_padded_with_empty_fields() {
        assert_eq!(
            texts_with_columns(b"a,b,c\n1\n", 3),
            vec![vec!["a", "b", "c"], vec!["1", "", ""]]
        );
    }

    #[test]
    fn long_row_exposes_extra_fields() {
        assert_eq!(
            texts_with_columns(b"a,b\n1,2,3\n", 2),
            vec![vec!["a", "b"], vec!["1", "2", "3"]]
        );
    }

    fn small_fields(max_field_bytes: usize) -> TableLimits {
        TableLimits {
            max_field_bytes,
            ..TableLimits::default()
        }
    }

    #[test]
    fn field_over_the_limit_is_truncated_and_flagged() {
        let rows = cells_with(b"abcdefgh,x\n", 0, small_fields(4));

        assert_eq!(
            (rows[0][0].text.as_str(), rows[0][0].truncated),
            ("abcd", true)
        );
    }

    #[test]
    fn field_under_the_limit_is_not_flagged() {
        let rows = cells_with(b"abcd,x\n", 0, small_fields(4));

        assert_eq!(
            (rows[0][0].text.as_str(), rows[0][0].truncated),
            ("abcd", false)
        );
    }

    #[test]
    fn truncation_never_splits_a_utf8_character() {
        let rows = cells_with("abé\n".as_bytes(), 0, small_fields(3));

        assert_eq!(
            (rows[0][0].text.as_str(), rows[0][0].truncated),
            ("ab", true)
        );
    }

    fn reader_over(content: &[u8], limits: TableLimits) -> RowReader {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        std::fs::write(&path, content).unwrap();
        let layout = Layout {
            encoding: TableEncoding::Utf8,
            separator: TableSeparator::Comma,
            columns: 0,
        };
        RowReader::open(&path, layout, 0, limits).unwrap()
    }

    const UNCLOSED: &[u8] = b"a,b\n\"zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz";

    fn small_records(max_record_bytes: u64) -> TableLimits {
        TableLimits {
            max_record_bytes,
            ..TableLimits::default()
        }
    }

    #[test]
    fn record_over_the_limit_fails_with_record_too_large() {
        let mut reader = reader_over(UNCLOSED, small_records(100));
        reader.next_row().unwrap();

        let result = reader.next_row();

        assert!(matches!(result, Err(RowError::RecordTooLarge)));
    }

    #[test]
    fn rows_before_the_oversized_record_are_still_returned() {
        let mut reader = reader_over(UNCLOSED, small_records(100));

        let first = reader.next_row().unwrap().unwrap();

        assert_eq!(first[0].text, "a");
    }

    #[test]
    fn utf16_rows_are_read_and_their_offsets_are_file_bytes() {
        let units: Vec<u16> = "a,é\nb,c\n".encode_utf16().collect();
        let bytes: Vec<u8> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        std::fs::write(&path, [&[0xff, 0xfe][..], &bytes].concat()).unwrap();
        let layout = Layout {
            encoding: TableEncoding::Utf16Le,
            separator: TableSeparator::Comma,
            columns: 0,
        };
        let mut reader = RowReader::open(&path, layout, 2, TableLimits::default()).unwrap();

        let first = reader.next_row().unwrap().unwrap();

        // The first row is "a,é\n": 4 characters of 2 bytes, after the 2 of the mark.
        assert_eq!((first[1].text.as_str(), reader.offset()), ("é", 10));
    }
}
