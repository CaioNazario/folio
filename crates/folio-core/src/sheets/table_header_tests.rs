//! The header of a sheet with Excel tables, through the table commands (spec
//! 12, "Aparência (XLSX)" and "Cabeçalho").

use crate::documents::test_docs::write_doc;
use crate::sheets::test_books::{
    Styles, book_with_tables, book_with_tables_dropping, font, row, sheet, text, xf,
    xlsx_with_styles,
};
use crate::tables::{CellKind, HeaderCellMetadata};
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

/// A sheet whose cell A1 is styled (bold) and B1 is not, over a data row.
fn styled_header_book() -> Vec<u8> {
    let data = [
        row(
            1,
            &[
                r#"<c r="A1" s="1" t="inlineStr"><is><t>Nome</t></is></c>"#.into(),
                text("B1", "Cidade"),
            ],
        ),
        row(2, &[text("A2", "Ana"), text("B2", "Recife")]),
    ]
    .concat();
    let styles = Styles {
        fonts: vec![font(false, false, 10.0), font(true, false, 10.0)],
        xfs: vec![xf(0, None, None), xf(1, None, None)],
        ..Styles::default()
    };
    xlsx_with_styles(&[sheet("Dados", &data)], &styles)
}

fn indexed_styled(workspace: &Workspace) -> Uuid {
    let path = write_doc(workspace, "Estilos.xlsx", &styled_header_book());
    workspace.index_file(&path).unwrap().unwrap().id
}

#[test]
fn omits_header_cell_metadata_when_the_fixed_header_has_no_styles() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, &names_and_people(), &[None]);

    let info = workspace.open_table(id).unwrap();

    assert!(info.has_header);
    assert_eq!(info.header_cell_metadata, None);
}

#[test]
fn returns_styled_cell_metadata_for_the_fixed_xlsx_header() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed_styled(&workspace);

    let info = workspace.open_table(id).unwrap();

    let expected = HeaderCellMetadata {
        kind: CellKind::Text,
        truncated: false,
        style: 0,
    };
    assert!(info.has_header);
    assert_eq!(info.columns, ["Nome", "Cidade"]);
    assert_eq!(info.header_cell_metadata, Some(vec![Some(expected), None]));
}

#[test]
fn moves_the_styled_first_row_between_header_and_data_when_toggled() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed_styled(&workspace);
    let first_cell = |info: &crate::tables::TableInfo| info.rows.rows[0][0].clone();

    let with = workspace.open_table(id).unwrap();
    let without = workspace.set_spreadsheet_header(id, false).unwrap();
    let again = workspace.set_spreadsheet_header(id, true).unwrap();

    assert!(with.header_cell_metadata.is_some());
    assert_eq!(first_cell(&with).text, "Ana");
    assert_eq!(without.header_cell_metadata, None);
    assert_eq!(first_cell(&without).text, "Nome");
    assert_eq!(first_cell(&without).style, Some(0));
    assert_eq!(again.header_cell_metadata, with.header_cell_metadata);
}
