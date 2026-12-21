//! A cell of `calamine` as a table cell: its text and its type (spec 12,
//! "Valores das células").

use calamine::{Data, ExcelDateTime};

use crate::tables::{CellKind, TableCell};

/// The table cell of `value`, its text cut at `max_bytes`; `None` when it is
/// empty.
pub fn cell_of(value: &Data, max_bytes: usize) -> Option<TableCell> {
    let (text, kind) = match value {
        Data::String(text) => (text.clone(), CellKind::Text),
        Data::Float(number) => (number.to_string(), CellKind::Number),
        Data::Int(number) => (number.to_string(), CellKind::Number),
        Data::DateTime(date) if date.is_datetime() => (iso_datetime(date), CellKind::Date),
        Data::Bool(value) => (value.to_string(), CellKind::Boolean),
        Data::Error(error) => (error.to_string(), CellKind::Error),
        Data::Empty => return None,
        Data::DateTimeIso(date) => (with_time(date), CellKind::Date),
        // An ISO duration (`PT36H`) is shown as written.
        Data::DurationIso(text) => (text.clone(), CellKind::Text),
        // A duration (`[h]:mm`) is written as an ISO duration, as the ODS
        // gives it.
        Data::DateTime(duration) => (iso_duration(duration.as_f64()), CellKind::Text),
    };
    Some(TableCell::cut(text, kind, max_bytes))
}

/// `days` as an ISO duration in hours, minutes and seconds (`PT36H00M00S`).
pub(crate) fn iso_duration(days: f64) -> String {
    let seconds = (days * 86_400.0).round() as i64;
    let (hours, rest) = (seconds / 3600, seconds % 3600);
    format!("PT{hours}H{:02}M{:02}S", rest / 60, rest % 60)
}

/// An ISO date (`2026-03-18`) with the time of day, midnight when it has
/// none.
fn with_time(date: &str) -> String {
    if date.contains('T') {
        return date.to_string();
    }
    format!("{date}T00:00:00")
}

/// The date and time of `date` as written on the sheet, without a time
/// zone: `YYYY-MM-DDTHH:MM:SS`.
fn iso_datetime(date: &ExcelDateTime) -> String {
    let (year, month, day, hour, minute, second, _) = date.to_ymd_hms_milli();
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}")
}

#[cfg(test)]
mod tests {
    use crate::documents::Format;
    use crate::sheets::Workbook;
    use crate::sheets::test_books::{number, ods, ods_table, row, sheet, text, xlsx, xlsx_styled};
    use crate::tables::{CellKind, TableCell, TableLimits};

    /// The cell A1 of the first sheet of `bytes`.
    fn a1(bytes: Vec<u8>, format: Format) -> TableCell {
        let mut workbook = Workbook::open(bytes, format).unwrap();
        let grid = workbook.load(1, TableLimits::default()).unwrap();
        grid.rows(0, 1).remove(0).remove(0)
    }

    fn cell(text: &str, kind: CellKind) -> TableCell {
        TableCell {
            text: text.to_string(),
            truncated: false,
            kind,
            style: None,
        }
    }

    #[test]
    fn text_cell_is_text() {
        let data = row(1, &[text("A1", "Ana")]);

        let a1 = a1(xlsx(&[sheet("Dados", &data)]), Format::Xlsx);

        assert_eq!(a1, cell("Ana", CellKind::Text));
    }

    #[test]
    fn number_cell_is_number() {
        let data = row(1, &[number("A1", "1234.5")]);

        let a1 = a1(xlsx(&[sheet("Dados", &data)]), Format::Xlsx);

        assert_eq!(a1, cell("1234.5", CellKind::Number));
    }

    /// A cell at A1 with style 0, whose number format is `format_id`.
    fn styled_a1(value: &str, format_id: u32, date1904: bool) -> TableCell {
        let data = row(1, &[format!(r#"<c r="A1" s="0"><v>{value}</v></c>"#)]);
        let bytes = xlsx_styled(&[sheet("Dados", &data)], &[format_id], date1904);
        a1(bytes, Format::Xlsx)
    }

    #[test]
    fn date_formatted_cell_is_local_iso_datetime() {
        // 46099 is 2026-03-18 since 1899-12-30; 0.895833... is 21:30.
        // Format 22 is the built-in `m/d/yy h:mm`.
        let a1 = styled_a1("46099.895833333336", 22, false);

        assert_eq!(a1, cell("2026-03-18T21:30:00", CellKind::Date));
    }

    #[test]
    fn date_in_1904_system_is_converted_from_1904() {
        // 44637 is 2026-03-18 since 1904-01-01, the Mac date system.
        let a1 = styled_a1("44637.895833333336", 22, true);

        assert_eq!(a1, cell("2026-03-18T21:30:00", CellKind::Date));
    }

    #[test]
    fn boolean_cell_is_boolean() {
        let data = row(1, &[r#"<c r="A1" t="b"><v>1</v></c>"#.to_string()]);

        let a1 = a1(xlsx(&[sheet("Dados", &data)]), Format::Xlsx);

        assert_eq!(a1, cell("true", CellKind::Boolean));
    }

    #[test]
    fn error_cell_is_its_code() {
        let data = row(1, &[r#"<c r="A1" t="e"><v>#DIV/0!</v></c>"#.to_string()]);

        let a1 = a1(xlsx(&[sheet("Dados", &data)]), Format::Xlsx);

        assert_eq!(a1, cell("#DIV/0!", CellKind::Error));
    }

    #[test]
    fn formula_cell_shows_its_cached_value() {
        let data = row(
            1,
            &[r#"<c r="A1"><f>SUM(B1:B2)</f><v>42</v></c>"#.to_string()],
        );

        let a1 = a1(xlsx(&[sheet("Dados", &data)]), Format::Xlsx);

        assert_eq!(a1, cell("42", CellKind::Number));
    }

    #[test]
    fn formula_without_cached_value_is_empty() {
        let formula = r#"<c r="A1"><f>SUM(C1:C2)</f></c>"#.to_string();
        let data = row(1, &[formula, text("B1", "Total")]);

        let a1 = a1(xlsx(&[sheet("Dados", &data)]), Format::Xlsx);

        assert_eq!(a1, TableCell::default());
    }

    #[test]
    fn ods_duration_is_text() {
        let duration = r#"<table:table-cell office:value-type="time" office:time-value="PT36H00M00S"><text:p>36:00:00</text:p></table:table-cell>"#;
        let table = ods_table(
            "Horas",
            false,
            &format!("<table:table-row>{duration}</table:table-row>"),
        );

        let a1 = a1(ods(&table), Format::Ods);

        assert_eq!(a1, cell("PT36H00M00S", CellKind::Text));
    }

    /// The cell A1 of an ODS whose only cell is `cell`.
    fn ods_a1(cell: &str) -> TableCell {
        let table = ods_table(
            "Dados",
            false,
            &format!("<table:table-row>{cell}</table:table-row>"),
        );
        a1(ods(&table), Format::Ods)
    }

    #[test]
    fn ods_date_is_local_iso_datetime() {
        let date = r#"<table:table-cell office:value-type="date" office:date-value="2026-03-18"><text:p>18/03/2026</text:p></table:table-cell>"#;

        assert_eq!(ods_a1(date), cell("2026-03-18T00:00:00", CellKind::Date));
    }

    #[test]
    fn xlsx_duration_is_iso_text() {
        // Format 46 is the built-in `[h]:mm:ss`: 1.5 days is 36 hours.
        let a1 = styled_a1("1.5", 46, false);

        assert_eq!(a1, cell("PT36H00M00S", CellKind::Text));
    }

    #[test]
    fn text_cell_over_field_limit_is_truncated() {
        let data = row(1, &[text("A1", "Açaí gelado")]);
        let limits = TableLimits {
            max_field_bytes: 4,
            ..TableLimits::default()
        };
        let mut workbook = Workbook::open(xlsx(&[sheet("Dados", &data)]), Format::Xlsx).unwrap();

        let a1 = workbook
            .load(1, limits)
            .unwrap()
            .rows(0, 1)
            .remove(0)
            .remove(0);

        let cut = TableCell {
            truncated: true,
            ..cell("Aça", CellKind::Text)
        };
        assert_eq!(a1, cut);
    }
}
