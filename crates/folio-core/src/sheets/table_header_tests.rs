//! The header of a sheet with Excel tables, through the table commands (spec
//! 12, "Aparência (XLSX)" and "Cabeçalho").

use crate::documents::test_docs::write_doc;
use crate::sheets::test_books::{book_with_tables, book_with_tables_dropping, row, text};
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

use uuid::Uuid;

/// Names on row 1, people below.
fn names_and_people() -> String {
    [
        row(1, &[text("A1", "Nome"), text("B1", "Cidade")]),
        row(2, &[text("A2", "Ana"), text("B2", "Recife")]),
    ]
    .concat()
}

/// Numbers on row 1, which no guess takes for names.
fn numbers() -> String {
    row(
        1,
        &[
            r#"<c r="A1"><v>1</v></c>"#.into(),
            r#"<c r="B1"><v>2</v></c>"#.into(),
        ],
    )
}

fn indexed(workspace: &Workspace, data: &str, tables: &[Option<&str>]) -> Uuid {
    let path = write_doc(workspace, "Tabelas.xlsx", &book_with_tables(data, tables));
    workspace.index_file(&path).unwrap().unwrap().id
}

#[test]
fn sheet_with_table_header_below_row_one_is_guessed_without_header() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let below = [Some(r#"<table ref="A3:B6"/>"#)];
    let id = indexed(&workspace, &names_and_people(), &below);

    let info = workspace.open_table(id).unwrap();

    assert_eq!((info.has_header, info.header_guessed), (false, true));
}

#[test]
fn sheet_with_table_header_on_row_one_is_guessed_with_header() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let on_top = [Some(r#"<table ref="A1:B6"/>"#)];
    let id = indexed(&workspace, &numbers(), &on_top);

    let info = workspace.open_table(id).unwrap();

    assert_eq!((info.has_header, info.header_guessed), (true, true));
}

#[test]
fn saved_header_choice_wins_over_the_table() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let on_top = [Some(r#"<table ref="A1:B6"/>"#)];
    let id = indexed(&workspace, &numbers(), &on_top);
    workspace.open_table(id).unwrap();

    let saved = workspace.set_spreadsheet_header(id, false).unwrap();
    workspace.close_table(id);
    let reopened = workspace.open_table(id).unwrap();

    assert_eq!((saved.has_header, saved.header_guessed), (false, false));
    assert_eq!(
        (reopened.has_header, reopened.header_guessed),
        (false, false)
    );
}

#[test]
fn sheet_without_styles_still_takes_the_table_header_guess() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let book = book_with_tables_dropping(
        "xl/styles.xml",
        &names_and_people(),
        &[Some(r#"<table ref="A4:B6"/>"#)],
    );
    let path = write_doc(&workspace, "SemEstilos.xlsx", &book);
    let id = workspace.index_file(&path).unwrap().unwrap().id;

    let info = workspace.open_table(id).unwrap();

    assert!(!info.has_header);
}

#[test]
fn absolute_table_reference_is_read() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let absolute = [Some(r#"<table ref="$A$1:$C$5"/>"#)];
    let id = indexed(&workspace, &names_and_people(), &absolute);

    let info = workspace.open_table(id).unwrap();

    assert_eq!(info.sheet_look.unwrap().header_rows, [1]);
    assert!(info.has_header);
}
