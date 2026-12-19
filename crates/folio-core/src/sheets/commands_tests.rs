//! Tests of the table commands on spreadsheets.

use uuid::Uuid;

use crate::documents::test_docs::write_doc;
use crate::recents::ReadingPosition;
use crate::sheets::SheetInfo;
use crate::sheets::test_books::{
    XlsxSheet, ods, ods_empty_rows, ods_row, ods_table, row, sheet, text, xlsx,
};
use crate::tables::TableRows;
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

pub(super) fn spreadsheet(workspace: &Workspace, name: &str, bytes: &[u8]) -> Uuid {
    let path = write_doc(workspace, name, bytes);
    workspace.index_file(&path).unwrap().unwrap().id
}

fn texts(rows: &TableRows) -> Vec<Vec<&str>> {
    let mut texts = Vec::new();
    for row in &rows.rows {
        texts.push(row.iter().map(|cell| cell.text.as_str()).collect());
    }
    texts
}

fn tab(number: u32, name: &str) -> SheetInfo {
    SheetInfo {
        number,
        name: name.to_string(),
    }
}

/// People on the first sheet, cities on the second.
fn people_and_cities() -> Vec<u8> {
    let people = [
        row(1, &[text("A1", "Nome"), text("B1", "Cidade")]),
        row(2, &[text("A2", "Ana"), text("B2", "Recife")]),
        row(3, &[text("A3", "Bia"), text("B3", "Natal")]),
    ];
    let cities = [
        row(1, &[text("A1", "Cidade")]),
        row(2, &[text("A2", "Olinda")]),
    ];
    xlsx(&[
        sheet("Pessoas", &people.concat()),
        sheet("Cidades", &cities.concat()),
    ])
}

#[test]
fn open_table_of_xlsx_returns_sheets_columns_and_first_rows() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());

    let info = workspace.open_table(id).unwrap();

    assert_eq!(
        info.sheets,
        Some(vec![tab(1, "Pessoas"), tab(2, "Cidades")])
    );
    assert_eq!(info.sheet, Some(1));
    assert_eq!((info.encoding, info.separator), (None, None));
    assert_eq!(info.columns, ["Nome", "Cidade"]);
    assert_eq!(texts(&info.rows), [["Ana", "Recife"], ["Bia", "Natal"]]);
    assert_eq!((info.rows.counted, info.rows.complete), (2, true));
}

#[test]
fn open_table_of_spreadsheet_opens_the_saved_sheet() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    workspace.record_opened(id).unwrap();
    let saved = ReadingPosition::Sheet { sheet: 2, row: 1 };
    workspace.save_position(id, saved).unwrap();

    let info = workspace.open_table(id).unwrap();

    assert_eq!((info.sheet, info.position), (Some(2), Some(saved)));
    assert_eq!(info.columns, ["Cidade"]);
    assert_eq!(texts(&info.rows), [["Olinda"]]);
}

#[test]
fn table_rows_of_another_sheet_loads_it() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    workspace.open_table(id).unwrap();

    let rows = workspace.table_sheet_rows(id, 2, 0, 10).unwrap();

    assert_eq!(texts(&rows), [["Olinda"]]);
    assert_eq!(workspace.open_table(id).unwrap().sheet, Some(2));
}

#[test]
fn table_rows_of_changed_spreadsheet_returns_document_changed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    workspace.open_table(id).unwrap();
    let other = xlsx(&[sheet("Outra", &row(1, &[text("A1", "mudou")]))]);
    std::fs::write(workspace.root().join("Cadastro.xlsx"), other).unwrap();

    let result = workspace.table_sheet_rows(id, 1, 0, 10);

    assert!(matches!(result, Err(crate::Error::DocumentChanged(changed)) if changed == id));
}

#[test]
fn close_table_releases_the_spreadsheet() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    workspace.open_table(id).unwrap();

    workspace.close_table(id);

    assert!(workspace.tables.get_sheet(id).is_none());
}

#[test]
fn spreadsheet_with_broken_xml_is_read_failed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let broken = crate::readers::test_docx::zip_of(&[("xl/workbook.xml", b"<workbook><sheets>")]);
    let id = spreadsheet(&workspace, "Quebrada.xlsx", &broken);

    let result = workspace.open_table(id);

    assert!(matches!(result, Err(crate::Error::ReadFailed(_))));
}

#[test]
fn sheet_position_is_accepted_only_for_spreadsheets() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let xlsx_id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    let csv_id = spreadsheet(&workspace, "Dados.csv", b"a,b\n1,2\n");
    for id in [xlsx_id, csv_id] {
        workspace.record_opened(id).unwrap();
    }
    let save = |id, position| workspace.save_position(id, position);

    assert!(save(xlsx_id, ReadingPosition::Sheet { sheet: 2, row: 3 }).is_ok());
    for (id, position) in [
        (csv_id, ReadingPosition::Sheet { sheet: 1, row: 1 }),
        (xlsx_id, ReadingPosition::Sheet { sheet: 0, row: 1 }),
        (xlsx_id, ReadingPosition::Sheet { sheet: 1, row: 0 }),
        (xlsx_id, ReadingPosition::Row { row: 1 }),
    ] {
        assert!(matches!(
            save(id, position),
            Err(crate::Error::InvalidPosition)
        ));
    }
}

#[test]
fn saved_sheet_that_vanished_opens_first_visible_sheet_at_row_1() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    workspace.record_opened(id).unwrap();
    workspace
        .save_position(id, ReadingPosition::Sheet { sheet: 2, row: 5 })
        .unwrap();
    let hidden = XlsxSheet {
        state: Some("hidden"),
        ..sheet("Cidades", "")
    };
    let one_tab = xlsx(&[sheet("Pessoas", &row(1, &[text("A1", "Nome")])), hidden]);
    std::fs::write(workspace.root().join("Cadastro.xlsx"), one_tab).unwrap();

    let info = workspace.open_table(id).unwrap();

    assert_eq!((info.sheet, info.position), (Some(1), None));
}

#[test]
fn set_table_header_on_spreadsheet_is_kept_for_the_loaded_sheet() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    workspace.open_table(id).unwrap();

    let info = workspace.set_table_header(id, false).unwrap();
    workspace.close_table(id);
    let reopened = workspace.open_table(id).unwrap();
    let other = workspace.open_table_sheet(id, 2).unwrap();

    assert_eq!(
        (info.has_header, info.columns),
        (false, vec!["A".into(), "B".into()])
    );
    assert_eq!(
        (reopened.has_header, reopened.header_guessed),
        (false, false)
    );
    assert_eq!((other.has_header, other.header_guessed), (true, true));
}

#[test]
fn table_rows_of_spreadsheet_reads_the_loaded_sheet() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    workspace.open_table_sheet(id, 2).unwrap();

    let rows = workspace.table_rows(id, 0, 10).unwrap();

    assert_eq!(texts(&rows), [["Olinda"]]);
}

/// Limits with `change` applied, for the spreadsheets of `workspace`.
fn use_limits(workspace: &Workspace, change: impl FnOnce(&mut crate::tables::TableLimits)) {
    let mut limits = crate::tables::TableLimits::default();
    change(&mut limits);
    workspace.tables.use_limits(limits);
}

#[test]
fn spreadsheet_over_max_document_bytes_is_too_large() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let bytes = people_and_cities();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &bytes);
    let limit = bytes.len() as u64 - 1;
    use_limits(&workspace, |limits| limits.max_package_bytes = limit);

    let result = workspace.open_table(id);

    assert!(matches!(result, Err(crate::Error::TooLarge { limit: l }) if l == limit));
}

#[test]
fn spreadsheet_inflating_past_limit_is_read_failed_before_calamine() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    // A valid workbook plus a part of zeros that deflates to almost nothing.
    let zeros = vec![0u8; 4 * 1024 * 1024];
    let mut bytes = people_and_cities();
    bytes = crate::sheets::test_books::with_part(&bytes, "xl/media/zeros.bin", &zeros);
    let id = spreadsheet(&workspace, "Bomba.xlsx", &bytes);
    use_limits(&workspace, |limits| limits.max_package_bytes = 1024 * 1024);

    let result = workspace.open_table(id);

    assert!((bytes.len() as u64) < 1024 * 1024);
    assert!(matches!(result, Err(crate::Error::ReadFailed(_))));
}

#[test]
fn xlsx_sheet_over_cell_limit_is_sheet_too_large() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    use_limits(&workspace, |limits| limits.max_sheet_cells = 5);

    let info = workspace.open_table(id).unwrap();
    let rows = workspace.table_rows(id, 0, 10);

    assert_eq!((info.sheet, info.sheet_too_large), (Some(1), Some(5)));
    assert_eq!(info.sheets.map(|tabs| tabs.len()), Some(2));
    assert!(info.columns.is_empty() && info.rows.rows.is_empty());
    assert!(matches!(
        rows,
        Err(crate::Error::SheetTooLarge { max_cells: 5 })
    ));
}

#[test]
fn other_sheets_open_when_one_is_too_large() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Cadastro.xlsx", &people_and_cities());
    use_limits(&workspace, |limits| limits.max_sheet_cells = 5);
    workspace.open_table(id).unwrap();

    let cities = workspace.open_table_sheet(id, 2).unwrap();

    assert_eq!((cities.sheet, cities.sheet_too_large), (Some(2), None));
    assert_eq!(texts(&cities.rows), [["Olinda"]]);
}

#[test]
fn ods_far_apart_cells_are_sheet_too_large() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    // A1, and the 10th column of row 2000: a used area of 2000 x 10 cells.
    let rows = [
        ods_row(1, 0, "a", 1),
        ods_empty_rows(1998),
        ods_row(1, 9, "b", 1),
    ];
    let id = spreadsheet(
        &workspace,
        "Longe.ods",
        &ods(&ods_table("Dados", false, &rows.concat())),
    );
    use_limits(&workspace, |limits| limits.max_sheet_cells = 1000);

    let result = workspace.open_table(id);

    assert!(matches!(
        result,
        Err(crate::Error::SheetTooLarge { max_cells: 1000 })
    ));
}

#[test]
fn ods_long_empty_prefixes_count_toward_the_limit() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    // Two rows of the file whose only cell is in column 800: the used area
    // is 2 x 1, but `calamine` keeps the 799 empty cells before each of them.
    let rows = [ods_row(1, 799, "x", 1), ods_row(1, 799, "y", 1)].concat();
    let id = spreadsheet(
        &workspace,
        "Prefixo.ods",
        &ods(&ods_table("Dados", false, &rows)),
    );
    use_limits(&workspace, |limits| limits.max_sheet_cells = 1000);

    let result = workspace.open_table(id);

    assert!(matches!(
        result,
        Err(crate::Error::SheetTooLarge { max_cells: 1000 })
    ));
}

#[test]
fn ods_cell_limit_sums_all_sheets() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    // 600 cells in each of two sheets: each fits 1000, both do not.
    let sheet = |name| ods_table(name, false, &ods_row(1, 0, "x", 600));
    let id = spreadsheet(
        &workspace,
        "Duas.ods",
        &ods(&[sheet("A"), sheet("B")].concat()),
    );
    use_limits(&workspace, |limits| limits.max_sheet_cells = 1000);

    let result = workspace.open_table(id);

    assert!(matches!(
        result,
        Err(crate::Error::SheetTooLarge { max_cells: 1000 })
    ));
}

#[test]
fn ods_single_far_cell_opens_without_dense_grid() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    // The only cell is at row 1,000,000, column 1000, with the default limit.
    let rows = [ods_empty_rows(999_999), ods_row(1, 999, "longe", 1)].concat();
    let id = spreadsheet(
        &workspace,
        "Longe.ods",
        &ods(&ods_table("Dados", false, &rows)),
    );

    let info = workspace.open_table(id).unwrap();

    let session = workspace.tables.get_sheet(id).unwrap();
    let state = session.lock();
    assert_eq!(state.view.grid.cells(), 1);
    assert_eq!(
        (state.view.grid.height(), state.view.grid.width()),
        (1_000_000, 1000)
    );
    assert_eq!(info.sheet_too_large, None);
}

/// Two sheets, "Pessoas" and "Cidades", protected by the password
/// "folio123": generated once by LibreOffice (UNO `storeToURL` with
/// `Password`), since `office-crypto` only decrypts (spec 12).
const PROTECTED: &[u8] = include_bytes!("../../tests/fixtures/xlsx/protegido.xlsx");

#[test]
fn protected_xlsx_without_password_is_password_required() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Protegida.xlsx", PROTECTED);

    let result = workspace.open_table(id);

    assert!(matches!(result, Err(crate::Error::PasswordRequired(_))));
}

#[test]
fn protected_xlsx_with_right_password_opens() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Protegida.xlsx", PROTECTED);

    let info = workspace.open_table_as(id, None, Some("folio123")).unwrap();

    assert_eq!(
        info.sheets,
        Some(vec![tab(1, "Pessoas"), tab(2, "Cidades")])
    );
    assert_eq!(info.columns, ["Nome", "Cidade"]);
    assert_eq!(texts(&info.rows), [["Ana", "Recife"]]);
}

#[test]
fn protected_xlsx_with_wrong_password_is_wrong_password() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Protegida.xlsx", PROTECTED);

    let result = workspace.open_table_as(id, None, Some("errada"));

    assert!(matches!(result, Err(crate::Error::WrongPassword(_))));
}

#[test]
fn protected_xlsx_switches_sheet_without_password() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = spreadsheet(&workspace, "Protegida.xlsx", PROTECTED);
    workspace.open_table_as(id, None, Some("folio123")).unwrap();

    let rows = workspace.table_sheet_rows(id, 2, 0, 10).unwrap();

    assert_eq!(texts(&rows), [["Olinda"]]);
}

#[test]
fn protected_ods_is_unsupported_protection() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let manifest = br#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"><manifest:encryption-data manifest:checksum-type="SHA1/1K" manifest:checksum="x"/></manifest:file-entry></manifest:manifest>"#;
    let entries = [
        (
            "mimetype",
            b"application/vnd.oasis.opendocument.spreadsheet".as_slice(),
        ),
        ("META-INF/manifest.xml", manifest.as_slice()),
        ("content.xml", b"cifrado"),
    ];
    let id = spreadsheet(
        &workspace,
        "Protegida.ods",
        &crate::readers::test_docx::zip_of(&entries),
    );

    let result = workspace.open_table(id);

    assert!(matches!(result, Err(crate::Error::UnsupportedProtection(found)) if found == id));
}

#[test]
fn rows_of_a_wide_sheet_are_capped_by_cells() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    // A cell in XFD1 makes the sheet 16,384 columns wide.
    let rows: Vec<String> = (1..=20)
        .map(|n| row(n, &[text(&format!("A{n}"), &n.to_string())]))
        .collect();
    let data = [rows.concat(), row(21, &[text("XFD21", "fim")])].concat();
    let id = spreadsheet(&workspace, "Larga.xlsx", &xlsx(&[sheet("Dados", &data)]));
    workspace.open_table(id).unwrap();
    workspace.set_table_header(id, false).unwrap();

    let first = workspace.table_sheet_rows(id, 1, 0, 500).unwrap();
    let next = workspace.table_sheet_rows(id, 1, 6, 500).unwrap();

    assert_eq!(first.rows.len(), 6);
    assert_eq!(next.rows[0][0].text, "7");
}
