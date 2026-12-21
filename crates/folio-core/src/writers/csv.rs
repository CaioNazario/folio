//! The CSV of a sheet: the used rectangle of its cells, with every value
//! written whole (spec 08, "XLSX → CSV").

use std::borrow::Cow;
use std::io::{self, Write};

use calamine::{Data, ExcelDateTime};

use crate::sheets::iso_duration;

/// A cell of a sheet: its row and column, from 0, and its value.
pub(crate) type SheetCell = (u32, u32, Data);

/// Writes the CSV of the sheet `cells` to `out`: UTF-8 with a BOM, comma
/// separated, quoted by RFC 4180 and with `\r\n` line ends. The cells may come
/// in any order; they are sorted by row and column.
pub(crate) fn write_sheet_csv(out: &mut impl Write, cells: &mut [SheetCell]) -> io::Result<()> {
    out.write_all(BOM.as_bytes())?;
    cells.sort_by_key(|cell| (cell.0, cell.1));
    let Some(rect) = Rect::of(cells) else {
        return Ok(());
    };
    let mut rows = cells.chunk_by(|a, b| a.0 == b.0).peekable();
    for row in rect.top..=rect.bottom {
        let in_row = rows.next_if(|cells| cells[0].0 == row);
        write_row(out, in_row.unwrap_or(&[]), &rect)?;
    }
    Ok(())
}

/// One line of the rectangle: the `cells` of a row, in column order.
fn write_row(out: &mut impl Write, cells: &[SheetCell], rect: &Rect) -> io::Result<()> {
    let mut cells = cells.iter().peekable();
    for column in rect.left..=rect.right {
        if column > rect.left {
            out.write_all(b",")?;
        }
        if let Some((_, _, value)) = cells.next_if(|cell| cell.1 == column) {
            out.write_all(quoted(&field_text(value)).as_bytes())?;
        }
    }
    out.write_all(b"\r\n")
}

/// The cells a CSV of `cells` writes: the area of its used rectangle.
pub(crate) fn used_area(cells: &[SheetCell]) -> u64 {
    Rect::of(cells).map_or(0, |rect| rect.area())
}

/// The used rectangle of a sheet: from its first to its last row and column
/// with a value.
struct Rect {
    top: u32,
    bottom: u32,
    left: u32,
    right: u32,
}

impl Rect {
    fn of(cells: &[SheetCell]) -> Option<Self> {
        let rows = cells.iter().map(|cell| cell.0);
        let columns = cells.iter().map(|cell| cell.1);
        Some(Self {
            top: rows.clone().min()?,
            bottom: rows.max()?,
            left: columns.clone().min()?,
            right: columns.max()?,
        })
    }

    fn area(&self) -> u64 {
        let rows = u64::from(self.bottom - self.top) + 1;
        rows * (u64::from(self.right - self.left) + 1)
    }
}

/// The byte order mark Excel needs to read the accents as UTF-8.
const BOM: &str = "\u{feff}";

/// The text of `value`.
fn field_text(value: &Data) -> Cow<'_, str> {
    match value {
        Data::String(text) => Cow::Borrowed(text),
        Data::Float(number) => number.to_string().into(),
        Data::Int(number) => number.to_string().into(),
        Data::DateTime(date) if date.is_datetime() => iso_date(date).into(),
        Data::DateTime(duration) => iso_duration(duration.as_f64()).into(),
        Data::DateTimeIso(text) | Data::DurationIso(text) => Cow::Borrowed(text),
        Data::Bool(value) => value.to_string().to_uppercase().into(),
        Data::Error(error) => error.to_string().into(),
        Data::Empty => Cow::Borrowed(""),
    }
}

/// `date` as `YYYY-MM-DD`, `YYYY-MM-DDTHH:MM:SS` when it has a time, or just
/// `HH:MM:SS` for a time of day alone (a serial below 1); the milliseconds
/// only when it has them.
fn iso_date(date: &ExcelDateTime) -> String {
    let (year, month, day, hour, minute, second, milli) = date.to_ymd_hms_milli();
    let time = format!("{hour:02}:{minute:02}:{second:02}");
    let time = if milli == 0 {
        time
    } else {
        format!("{time}.{milli:03}")
    };
    if (0.0..1.0).contains(&date.as_f64()) {
        return time;
    }
    let day = format!("{year:04}-{month:02}-{day:02}");
    match (hour, minute, second, milli) {
        (0, 0, 0, 0) => day,
        _ => format!("{day}T{time}"),
    }
}

/// `field` as RFC 4180 writes it: in quotes when it holds a comma, a quote
/// or a line break, with the quotes doubled.
fn quoted(field: &str) -> Cow<'_, str> {
    if !field.contains([',', '"', '\r', '\n']) {
        return Cow::Borrowed(field);
    }
    Cow::Owned(format!("\"{}\"", field.replace('"', "\"\"")))
}

#[cfg(test)]
mod tests {
    use calamine::{CellErrorType, ExcelDateTime, ExcelDateTimeType};

    use super::*;

    fn text(row: u32, column: u32, value: &str) -> SheetCell {
        (row, column, Data::String(value.to_string()))
    }

    fn csv_of(cells: &[SheetCell]) -> String {
        let mut out = Vec::new();
        write_sheet_csv(&mut out, &mut cells.to_vec()).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn csv_has_bom_comma_crlf_and_rfc4180_quotes() {
        let cells = [
            text(0, 0, "a"),
            text(0, 1, "b,c"),
            text(1, 0, "say \"hi\""),
            text(1, 1, "two\nlines"),
        ];

        let csv = csv_of(&cells);

        let expected = "\u{feff}a,\"b,c\"\r\n\"say \"\"hi\"\"\",\"two\nlines\"\r\n";
        assert_eq!(csv, expected);
    }

    #[test]
    fn csv_covers_the_used_rectangle() {
        let cells = [text(2, 1, "x"), text(4, 3, "y")];

        let csv = csv_of(&cells);

        assert_eq!(csv, "\u{feff}x,,\r\n,,\r\n,,y\r\n");
    }

    fn value(row: u32, column: u32, value: Data) -> SheetCell {
        (row, column, value)
    }

    #[test]
    fn numbers_keep_every_digit() {
        let cells = [
            value(0, 0, Data::Float(0.1 + 0.2)),
            value(0, 1, Data::Float(1e21)),
            value(0, 2, Data::Float(3.0)),
            value(0, 3, Data::Int(-7)),
            value(0, 4, Data::Float(-0.5)),
        ];

        let csv = csv_of(&cells);

        let expected = "\u{feff}0.30000000000000004,1000000000000000000000,3,-7,-0.5\r\n";
        assert_eq!(csv, expected);
    }

    fn date(serial: f64, is_1904: bool) -> Data {
        Data::DateTime(ExcelDateTime::new(
            serial,
            ExcelDateTimeType::DateTime,
            is_1904,
        ))
    }

    #[test]
    fn dates_are_iso_8601() {
        let cells = [
            value(0, 0, date(45750.0, false)),
            value(0, 1, date(45750.0 + (14.0 * 60.0 + 30.0) / 1440.0, false)),
            value(0, 2, date(44288.0, true)),
            value(0, 3, Data::DateTimeIso("2025-04-03T14:30:00Z".to_string())),
            value(0, 4, Data::DurationIso("PT36H".to_string())),
            value(0, 5, date(45750.0 + 0.25 / 86400.0, false)),
        ];

        let csv = csv_of(&cells);

        let expected = "\u{feff}2025-04-03,2025-04-03T14:30:00,2025-04-03,2025-04-03T14:30:00Z,PT36H,2025-04-03T00:00:00.250\r\n";
        assert_eq!(csv, expected);
    }

    #[test]
    fn booleans_and_errors_are_written_as_text() {
        let cells = [
            value(0, 0, Data::Bool(true)),
            value(0, 1, Data::Bool(false)),
            value(0, 2, Data::Error(CellErrorType::Div0)),
            value(0, 3, Data::Error(CellErrorType::NA)),
        ];

        let csv = csv_of(&cells);

        assert_eq!(csv, "\u{feff}TRUE,FALSE,#DIV/0!,#N/A\r\n");
    }

    #[test]
    fn long_text_is_not_truncated() {
        let long = "x".repeat(40 * 1024);
        let cells = [text(0, 0, &long)];

        let csv = csv_of(&cells);

        assert_eq!(csv, format!("\u{feff}{long}\r\n"));
    }

    #[test]
    fn rows_out_of_order_keep_every_value() {
        let cells = [text(4, 1, "late"), text(2, 0, "early"), text(2, 2, "end")];

        let csv = csv_of(&cells);

        assert_eq!(csv, "\u{feff}early,,end\r\n,,\r\n,late,\r\n");
    }

    #[test]
    fn time_only_cells_are_written_as_time() {
        let cells = [value(0, 0, date((14.0 * 60.0 + 30.0) / 1440.0, false))];

        let csv = csv_of(&cells);

        assert_eq!(csv, "\u{feff}14:30:00\r\n");
    }

    #[test]
    fn durations_are_iso_8601() {
        let duration = ExcelDateTime::new(1.5, ExcelDateTimeType::TimeDelta, false);
        let cells = [value(0, 0, Data::DateTime(duration))];

        let csv = csv_of(&cells);

        assert_eq!(csv, "\u{feff}PT36H00M00S\r\n");
    }

    #[test]
    fn text_starting_with_equals_is_kept_as_is() {
        let cells = [
            text(0, 0, "=1+1"),
            text(0, 1, "+a"),
            text(0, 2, "-b"),
            text(0, 3, "@c"),
        ];

        let csv = csv_of(&cells);

        assert_eq!(csv, "\u{feff}=1+1,+a,-b,@c\r\n");
    }
}
