//! Tests of the table commands on spreadsheets.

use uuid::Uuid;

use crate::documents::test_docs::write_doc;
use crate::recents::ReadingPosition;
use crate::sheets::SheetInfo;
use crate::sheets::test_books::{XlsxSheet, row, sheet, text, xlsx};
use crate::tables::TableRows;
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

fn spreadsheet(workspace: &Workspace, name: &str, bytes: &[u8]) -> Uuid {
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
