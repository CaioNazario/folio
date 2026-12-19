//! The column widths and the Excel tables of an XLSX (spec 12, "Aparência
//! (XLSX)").

use crate::documents::Format;
use crate::sheets::test_books::{
    REL_NS, book_with_tables, map_parts, number, row, xlsx_with_layout,
};
use crate::sheets::xlsx_look;
use crate::sheets::{Grid, SheetLook, Workbook};
use crate::tables::TableLimits;

/// The grid of the first sheet of `bytes`.
fn grid_of(bytes: Vec<u8>) -> Grid {
    let mut workbook = Workbook::open(bytes, Format::Xlsx).unwrap();
    workbook.load(1, TableLimits::default()).unwrap()
}

/// Four cells on row 1, so the sheet is four columns wide.
fn four_cells() -> String {
    let cells: Vec<String> = ["A1", "B1", "C1", "D1"]
        .iter()
        .map(|at| number(at, "1"))
        .collect();
    row(1, &cells)
}

/// The look of a sheet with four columns, whose `<worksheet>` holds `head`
/// before the data.
fn look_with_head(head: &str) -> SheetLook {
    let data = four_cells();
    let grid = grid_of(xlsx_with_layout("Dados", (head, &data, ""), &[]));
    grid.look().expect("the sheet has a look")
}

#[test]
fn column_width_comes_from_the_cols_element() {
    let cols = r#"<cols><col min="1" max="2" width="12.5" customWidth="1"/><col min="4" max="4" width="30" customWidth="1"/></cols>"#;

    let look = look_with_head(cols);

    assert_eq!(look.widths, [Some(12.5), Some(12.5), None, Some(30.0)]);
}

#[test]
fn columns_without_width_take_the_default_width() {
    let head = r#"<sheetFormatPr defaultColWidth="9.5"/><cols><col min="1" max="1" width="20" customWidth="1"/></cols>"#;

    let look = look_with_head(head);

    assert_eq!(look.default_width, Some(9.5));
    assert_eq!(look.widths, [Some(20.0), None, None, None]);
}

/// The look of a sheet with the tables `tables`.
fn look_with_tables(tables: &[Option<&str>]) -> SheetLook {
    grid_of(book_with_tables(&four_cells(), tables))
        .look()
        .expect("the sheet has a look")
}

#[test]
fn excel_table_header_row_is_a_header_row() {
    let tables = [
        Some(r#"<table ref="A9:B20"/>"#),
        Some(r#"<table ref="D4:E10"/>"#),
        Some(r#"<table ref="G4:H105"/>"#),
    ];

    let look = look_with_tables(&tables);

    assert_eq!(look.header_rows, [4, 9]);
}

#[test]
fn table_without_header_row_has_no_header_row() {
    let tables = [
        Some(r#"<table ref="A2:B5" headerRowCount="0"/>"#),
        Some(r#"<table ref="D7:E9"/>"#),
    ];

    let look = look_with_tables(&tables);

    assert_eq!(look.header_rows, [7]);
}

#[test]
fn missing_table_part_is_ignored() {
    let tables = [
        Some(r#"<table ref="A2:B5""#),
        None,
        Some(r#"<table ref="D7:E9"/>"#),
    ];

    let look = look_with_tables(&tables);

    assert_eq!(look.header_rows, [7]);
}

#[test]
fn table_targets_can_start_at_the_package_root_without_a_slash() {
    let book = book_with_tables(&four_cells(), &[Some(r#"<table ref="A4:B6"/>"#)]);
    for target in [
        "xl/tables/table1.xml",
        "/xl/tables/table1.xml",
        "../tables/table1.xml",
    ] {
        let addressed = map_parts(&book, |name, content| {
            let content = if name == "xl/worksheets/_rels/sheet1.xml.rels" {
                content.replace("../tables/table1.xml", target)
            } else {
                content
            };
            (name.to_string(), content)
        });

        let headers = grid_of(addressed).look().map(|look| look.header_rows);

        assert_eq!(headers, Some(vec![4]), "{target}");
    }
}

#[test]
fn huge_header_row_count_is_capped() {
    let table = r#"<table ref="A1:A1048576" headerRowCount="4000000000"/>"#;

    let look = look_with_tables(&[Some(table)]);

    assert!(
        look.header_rows.len() <= 16,
        "{} rows",
        look.header_rows.len()
    );
}

#[test]
fn repeated_table_parts_are_read_once() {
    let ids: String = ["rId1", "rId1", "rId2", "rId3"]
        .iter()
        .map(|id| format!(r#"<tablePart xmlns:r="{REL_NS}" r:id="{id}"/>"#))
        .collect();
    let rels: String = (1..=3)
        .map(|n| format!(r#"<Relationship Id="rId{n}" Target="../tables/table1.xml"/>"#))
        .collect();
    let rels = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
    );
    let table = r#"<table ref="A4:B6"/>"#;
    let extra = [
        ("xl/worksheets/_rels/sheet1.xml.rels", rels.as_str()),
        ("xl/tables/table1.xml", table),
    ];
    let book = xlsx_with_layout("Dados", ("", &four_cells(), &ids), &extra);

    let styles = xlsx_look::read(&book, 1).expect("the sheet has a look");

    assert_eq!(styles.tables, 1);
    assert_eq!(styles.header_rows, [4]);
}

#[test]
fn invalid_column_widths_are_ignored() {
    let head = r#"<sheetFormatPr defaultColWidth="1e40"/><cols><col min="1" max="1" width="255" customWidth="1"/><col min="2" max="2" width="NaN"/><col min="3" max="3" width="-1"/><col min="4" max="4" width="256"/></cols>"#;

    let look = look_with_head(head);

    assert_eq!(look.widths, [Some(255.0), None, None, None]);
    assert_eq!(look.default_width, None);
}

#[test]
fn overlapping_column_runs_keep_one_width() {
    let head = r#"<cols><col min="1" max="4" width="10"/><col min="2" max="3" width="20"/></cols>"#;

    let look = look_with_head(head);

    assert_eq!(look.widths, [Some(10.0); 4]);
}

/// `book` with every part of `xl/` moved to the root of the package.
fn at_the_root(book: &[u8]) -> Vec<u8> {
    map_parts(book, |name, content| {
        let name = name.replace("xl/", "").replace("worksheets/", "");
        let content = content.replace("Target=\"xl/", "Target=\"");
        (name, content.replace("Target=\"worksheets/", "Target=\""))
    })
}

#[test]
fn table_of_a_sheet_at_the_package_root_is_read() {
    let book = book_with_tables(&four_cells(), &[Some(r#"<table ref="D4:E10"/>"#)]);

    let look = grid_of(at_the_root(&book))
        .look()
        .expect("the sheet has a look");

    assert_eq!(look.header_rows, [4]);
}
