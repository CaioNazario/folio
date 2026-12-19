//! The parts of the package of an XLSX, found as `calamine` finds them, and
//! the limit of cells for the look (spec 12, "Aparência (XLSX)").

use crate::documents::Format;
use crate::sheets::commands_tests::spreadsheet;
use crate::sheets::styles_tests::{grid_of, with_font};
use crate::sheets::test_books::{
    Styles, book_with_tables, font, map_parts, row, sheet, with_part, xf, xlsx, xlsx_with_styles,
};
use crate::sheets::xlsx_look;
use crate::sheets::xlsx_package::Package;
use crate::sheets::xlsx_plain::without_styles;
use crate::sheets::{Grid, Workbook};
use crate::tables::TableLimits;
use crate::workspace::test_env::TestEnv;

#[test]
fn open_table_rejects_invalid_column_references() {
    for reference in ["XFE1", "MWLQKWU1", "??"] {
        let data = format!(r#"<row><c r="A1"><v>1</v></c><c r="{reference}"><v>2</v></c></row>"#);
        assert_sheet_read_failed(&data);
    }
}

#[test]
fn open_table_rejects_invalid_row_references() {
    for reference in ["1048577", "4294967295", "x"] {
        let data = format!(r#"<row r="{reference}"><c><v>1</v></c></row>"#);
        assert_sheet_read_failed(&data);
    }
}

fn assert_sheet_read_failed(data: &str) {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Invalid.xlsx", &xlsx(&[sheet("Dados", data)]));
    let result = workspace.open_table(id);

    assert!(
        matches!(result, Err(crate::Error::ReadFailed(ref found)) if *found == id),
        "{result:?}"
    );
}

/// A workbook whose A1 is bold, with the name of each part given by `rename`
/// and the package relationships changed by `rels`.
fn bold_book(rename: impl Fn(&str) -> String, rels: impl Fn(String) -> String) -> Vec<u8> {
    let styles = with_font(font(true, false, 10.0));
    let data = row(1, &[r#"<c r="A1" s="1"><v>1</v></c>"#.to_string()]);
    let book = xlsx_with_styles(&[sheet("Dados", &data)], &styles);
    map_parts(&book, |name, content| match name {
        "_rels/.rels" => (name.to_string(), rels(content)),
        _ => (rename(name), content),
    })
}

fn is_bold_a1(grid: &Grid) -> bool {
    let a1 = grid.rows(0, 1).remove(0).remove(0);
    let look = grid.look();
    let style = a1.style.and_then(|i| look?.styles.get(i as usize).cloned());
    style.is_some_and(|style| style.bold)
}

#[test]
fn part_names_are_matched_ignoring_case() {
    let rename = |name: &str| match name {
        "xl/styles.xml" => "XL/Styles.xml".to_string(),
        "xl/worksheets/sheet1.xml" => "XL/Worksheets/Sheet1.xml".to_string(),
        other => other.to_string(),
    };

    let grid = grid_of(bold_book(rename, |rels| rels));

    assert!(is_bold_a1(&grid));
}

#[test]
fn workbook_path_comes_from_the_package_rels() {
    let rename = |name: &str| name.replacen("xl/", "docs/", 1);
    let rels = |rels: String| rels.replace("xl/workbook.xml", "docs/workbook.xml");

    let grid = grid_of(bold_book(rename, rels));

    assert!(is_bold_a1(&grid));
}

#[test]
fn empty_styled_cells_do_not_grow_past_the_cell_limit() {
    let mut cells: Vec<String> = (1..=10)
        .map(|n| format!(r#"<c r="A{n}" s="1"><v/></c>"#))
        .collect();
    cells.push(r#"<c r="B1" s="1"><v>7</v></c>"#.to_string());
    let data = row(1, &cells);
    let book = xlsx_with_styles(
        &[sheet("Dados", &data)],
        &with_font(font(true, false, 10.0)),
    );
    let mut workbook = Workbook::open(book, Format::Xlsx).unwrap();
    let limits = TableLimits {
        max_sheet_cells: 5,
        ..TableLimits::default()
    };

    let grid = workbook.load(1, limits).unwrap();

    assert_eq!(grid.cells(), 1);
    assert_eq!(grid.look(), None);
}

#[test]
fn package_without_styles_is_not_copied_to_retry() {
    let rename = |name: &str| name.replace("xl/styles.xml", "xl/other.xml");
    let without = bold_book(rename, |rels| rels);
    let with = bold_book(str::to_string, |rels| rels);

    assert_eq!(without_styles(&without), None);
    assert!(without_styles(&with).is_some());
}

#[test]
fn retry_drops_the_styles_part_calamine_reads() {
    let rename = |name: &str| name.replacen("xl/", "book/", 1);
    let rels = |rels: String| rels.replace("xl/workbook.xml", "book/workbook.xml");
    let book = map_parts(&bold_book(rename, rels), |name, content| {
        let broken = name == "book/styles.xml";
        (
            name.to_string(),
            if broken {
                "<styleSheet".into()
            } else {
                content
            },
        )
    });

    let grid = grid_of(book);

    let a1 = grid.rows(0, 1).remove(0).remove(0);
    assert_eq!((a1.text.as_str(), a1.style), ("1", None));
}

#[test]
fn retry_reads_the_workbook_in_an_escaped_directory_target() {
    let rename = |name: &str| name.replacen("xl/", "book & data/", 1);
    let rels = |rels: String| rels.replace("xl/workbook.xml", "book &amp; data/");
    let book = map_parts(&bold_book(rename, rels), |name, content| {
        let content = match name {
            "book & data/styles.xml" => "<styleSheet".into(),
            "book & data/worksheets/sheet1.xml" => alternate_sheet("1", 14),
            _ => content,
        };
        (name.to_string(), content)
    });
    let loaded = Workbook::open(book, Format::Xlsx)
        .and_then(|mut book| book.load(1, TableLimits::default()));
    let actual = loaded.ok().map(|grid| {
        let a1 = grid.rows(0, 1).remove(0).remove(0);
        (a1.text, a1.style, grid.look().map(|look| look.widths))
    });

    assert_eq!(actual, Some(("1".into(), None, Some(vec![Some(14.0)]))));
}

#[test]
fn styles_part_is_next_to_the_workbook() {
    let rels = |rels: String| {
        let other = r#"<Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="theme/styles1.xml"/></Relationships>"#;
        rels.replace("</Relationships>", other)
    };
    let book = bold_book(str::to_string, |rels| rels);
    let book = map_parts(&book, |name, content| match name {
        "xl/_rels/workbook.xml.rels" => (name.to_string(), rels(content)),
        _ => (name.to_string(), content),
    });
    let book = with_part(&book, "xl/theme/styles1.xml", b"<styleSheet");

    assert!(is_bold_a1(&grid_of(book)));
}

/// `book` with a width on its first column.
fn with_widths(book: &[u8]) -> Vec<u8> {
    let cols = r#"<cols><col min="1" max="1" width="12.5" customWidth="1"/></cols><sheetData>"#;
    map_parts(book, |name, content| {
        let sheet = name == "xl/worksheets/sheet1.xml";
        let content = if sheet {
            content.replace("<sheetData>", cols)
        } else {
            content
        };
        (name.to_string(), content)
    })
}

#[test]
fn styles_past_the_cell_limit_keep_widths_and_tables() {
    let mut cells: Vec<String> = (1..=10)
        .map(|n| format!(r#"<c r="A{n}" s="1"><v/></c>"#))
        .collect();
    cells.push(r#"<c r="B1"><v>1</v></c>"#.to_string());
    let table = Some(r#"<table ref="A1:B3"/>"#);
    let book = book_with_tables(&row(1, &cells), &[table]);
    let book = with_widths(&book);

    let look = load_within(book, 5).look().expect("the sheet has a look");

    assert_eq!(look.styles, []);
    assert_eq!(look.widths, [Some(12.5), None]);
    assert_eq!(look.header_rows, [1]);
}
#[test]
fn workbook_target_dot_segments_are_kept_like_calamine() {
    let dotted = |rels: String| rels.replace("Target=\"xl/", "Target=\"./xl/");
    let book = bold_book(str::to_string, dotted);
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&book)).unwrap();

    let path = Package::new(&mut archive).workbook_path();

    assert_eq!(path.as_deref(), Some("./xl/workbook.xml"));
    assert!(xlsx_look::read(&book, 1).is_none());
}

#[test]
fn worksheet_width_comes_from_the_same_part_as_the_values() {
    let book = with_widths(&bold_book(str::to_string, |rels| rels));
    for target in [
        "./worksheets/sheet1.xml",
        "../xl/worksheets/sheet1.xml",
        "worksheets/État.xml",
    ] {
        let grid = grid_of(book_with_competing_sheet(&book, target));
        let rows = grid.rows(0, 1);
        let widths = grid.look().map(|look| look.widths);

        assert_eq!(
            (rows[0][0].text.as_str(), widths),
            ("2", Some(vec![Some(19.0)])),
            "{target}"
        );
    }
}

fn alternate_sheet(value: &str, width: u32) -> String {
    format!(
        r#"<worksheet><cols><col min="1" max="1" width="{width}" customWidth="1"/></cols><sheetData><row><c r="A1" s="1"><v>{value}</v></c></row></sheetData></worksheet>"#
    )
}

fn book_with_competing_sheet(book: &[u8], target: &str) -> Vec<u8> {
    let addressed = map_parts(book, |name, content| {
        let content = if name == "xl/_rels/workbook.xml.rels" {
            content.replace("worksheets/sheet1.xml", target)
        } else {
            content
        };
        (name.to_string(), content)
    });
    let part = format!("xl/{target}");
    let alternate = alternate_sheet("2", 19);
    let actual = with_part(&addressed, &part, alternate.as_bytes());
    if target.is_ascii() {
        return actual;
    }
    with_part(
        &actual,
        "xl/worksheets/état.xml",
        alternate_sheet("3", 8).as_bytes(),
    )
}

fn load_within(book: Vec<u8>, max_sheet_cells: u32) -> Grid {
    let mut workbook = Workbook::open(book, Format::Xlsx).unwrap();
    let limits = TableLimits {
        max_sheet_cells,
        ..TableLimits::default()
    };
    workbook.load(1, limits).unwrap()
}

#[test]
fn plain_cells_do_not_count_toward_the_style_limit() {
    let styles = Styles {
        fonts: vec![font(false, false, 10.0), font(true, false, 10.0)],
        xfs: vec![xf(0, None, None), xf(1, None, None)],
        ..Styles::default()
    };
    let mut cells: Vec<String> = (1..=10)
        .map(|n| format!(r#"<c r="A{n}"><v/></c>"#))
        .collect();
    cells.push(r#"<c r="B1" s="1"><v>7</v></c>"#.to_string());
    let book = xlsx_with_styles(&[sheet("Dados", &row(1, &cells))], &styles);

    let grid = load_within(book, 5);

    let row = grid.rows(0, 1).remove(0);
    let seven = row
        .iter()
        .find(|cell| cell.text == "7")
        .expect("the cell 7");
    assert!(seven.style.is_some());
}
