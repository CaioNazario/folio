//! Whether the first row of a table names its columns, and the names of the
//! columns when it does not (spec 12, "Cabeçalho").

/// Whether `first_row` looks like a header: no empty field, and no number or
/// date.
pub fn looks_like_header(first_row: &[String]) -> bool {
    first_row
        .iter()
        .all(|field| !field.is_empty() && !is_number(field) && !is_date(field))
}

/// The names of `count` columns: the first row when it is the header, else
/// A, B, C... as in a spreadsheet.
pub fn column_names(first_row: &[String], has_header: bool, count: usize) -> Vec<String> {
    if has_header {
        let mut names = first_row.to_vec();
        names.resize(count, String::new());
        return names;
    }
    (0..count).map(spreadsheet_name).collect()
}

/// A, B... Z, AA, AB... for the column at `index`, from 0.
fn spreadsheet_name(index: usize) -> String {
    let mut name = Vec::new();
    let mut rest = index + 1;
    while rest > 0 {
        name.push(b'A' + ((rest - 1) % 26) as u8);
        rest = (rest - 1) / 26;
    }
    name.reverse();
    String::from_utf8_lossy(&name).into_owned()
}

/// `YYYY-MM-DD`, `DD/MM/YYYY` or `DD-MM-YYYY`, with an optional time.
fn is_date(field: &str) -> bool {
    let date = field.split([' ', 'T']).next().unwrap_or(field);
    let parts: Vec<&str> = date.split(['-', '/']).collect();
    let digits =
        |part: &&str, len: usize| part.len() == len && part.bytes().all(|b| b.is_ascii_digit());
    match parts.as_slice() {
        [year, month, day] if digits(year, 4) => digits(month, 2) && digits(day, 2),
        [day, month, year] => digits(day, 2) && digits(month, 2) && digits(year, 4),
        _ => false,
    }
}

/// An integer or decimal, with `,` or `.` and an optional sign.
fn is_number(field: &str) -> bool {
    let unsigned = field.strip_prefix(['+', '-']).unwrap_or(field);
    let (whole, fraction) = unsigned.split_once(['.', ',']).unwrap_or((unsigned, "0"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    digits(whole) && digits(fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(fields: &[&str]) -> Vec<String> {
        fields.iter().map(|field| field.to_string()).collect()
    }

    #[test]
    fn text_first_row_is_header() {
        assert!(looks_like_header(&row(&["name", "city"])));
    }

    #[test]
    fn first_row_with_empty_field_is_not_header() {
        assert!(!looks_like_header(&row(&["name", ""])));
    }

    #[test]
    fn first_row_with_integer_is_not_header() {
        assert!(!looks_like_header(&row(&["name", "42"])));
    }

    #[test]
    fn first_row_with_signed_decimal_is_not_header() {
        for field in ["3.14", "-2,5", "+7", "1,000"] {
            assert!(!looks_like_header(&row(&["name", field])), "{field}");
        }
    }

    #[test]
    fn first_row_with_iso_date_is_not_header() {
        assert!(!looks_like_header(&row(&["name", "2024-03-15"])));
    }

    #[test]
    fn first_row_with_br_dates_is_not_header() {
        for field in ["15/03/2024", "15-03-2024"] {
            assert!(!looks_like_header(&row(&["name", field])), "{field}");
        }
    }

    #[test]
    fn first_row_with_date_and_time_is_not_header() {
        for field in [
            "2024-03-15 10:30",
            "2024-03-15T10:30:00",
            "15/03/2024 10:30:15",
        ] {
            assert!(!looks_like_header(&row(&["name", field])), "{field}");
        }
    }

    #[test]
    fn first_row_of_words_with_digits_is_header() {
        assert!(looks_like_header(&row(&["q1 2024", "v2"])));
    }

    #[test]
    fn columns_are_named_a_b_c_without_header() {
        let names = column_names(&row(&["x", "y", "z"]), false, 3);

        assert_eq!(names, row(&["A", "B", "C"]));
    }

    #[test]
    fn columns_after_z_are_aa_ab() {
        let names = column_names(&[], false, 28);

        assert_eq!(names[25..], row(&["Z", "AA", "AB"]));
    }

    #[test]
    fn header_names_come_from_first_row_when_header() {
        let names = column_names(&row(&["name", "city"]), true, 2);

        assert_eq!(names, row(&["name", "city"]));
    }
}
