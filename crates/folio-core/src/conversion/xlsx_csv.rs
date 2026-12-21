//! XLSX → CSV: one CSV per sheet that has cells, in a new folder (spec 08,
//! "XLSX → CSV").

use std::borrow::Cow;
use std::ffi::OsString;
use std::io::BufWriter;

use uuid::Uuid;

use super::folder::{FolderWriter, PublishedFolder, number};
use super::write::WriteFailure;
use super::{Control, Stage};
use crate::documents::{Document, Format};
use crate::readers::{ReadError, check_inflated, package_bytes};
use crate::sheets::{RawCells, Workbook};
use crate::tables::TableLimits;
use crate::workspace::Workspace;
use crate::writers::{SheetCell, used_area, write_sheet_csv};
use crate::{Error, Result};

impl Workspace {
    /// Publishes the CSV files of the XLSX `bytes` as a folder next to
    /// `original`; all the sheets or none. Each sheet is read and written in
    /// turn, so only one is in memory at a time.
    pub(super) fn publish_xlsx_csv(
        &self,
        original: &Document,
        bytes: Vec<u8>,
        password: Option<&str>,
        control: &Control,
    ) -> Result<PublishedFolder> {
        let id = original.id;
        let limits = self.tables.limits();
        let mut book =
            open_book(bytes, password, limits.max_package_bytes).map_err(|e| Error::read(id, e))?;
        control.report(Stage::Writing, None);
        self.publish_folder_of(original, control, |writer| {
            write_sheets(writer, &mut book, id, &limits, control)
        })
    }
}

/// Reads and writes the sheets of `book` one after the other, as the files of
/// `writer`.
fn write_sheets(
    writer: &mut FolderWriter,
    book: &mut Workbook,
    id: Uuid,
    limits: &TableLimits,
    control: &Control,
) -> std::result::Result<(), WriteFailure> {
    let names = book.cell_sheet_names();
    let mut budget = limits.max_csv_bytes;
    for (index, name) in names.iter().enumerate() {
        if control.is_cancelled() {
            return Err(WriteFailure::Cancelled);
        }
        let mut cells =
            sheet_cells(book, name, id, limits, &mut budget).map_err(WriteFailure::Publish)?;
        let file = csv_file_name(index + 1, names.len(), name);
        writer.add_with(&file, |out| {
            write_sheet_csv(&mut BufWriter::new(out), &mut cells)
        })?;
    }
    Ok(())
}

/// The XLSX in `bytes`, decrypted with `password` when protected and checked
/// against the inflated size limit `max`.
fn open_book(
    bytes: Vec<u8>,
    password: Option<&str>,
    max: u64,
) -> std::result::Result<Workbook, ReadError> {
    let decrypted = match package_bytes(&bytes, password)? {
        Cow::Owned(decrypted) => Some(decrypted),
        Cow::Borrowed(_) => None,
    };
    let package = decrypted.unwrap_or(bytes);
    check_inflated(&package, max)?;
    Workbook::open(package, Format::Xlsx)
}

/// The cells of the sheet `name`, refused when the sheet or the CSV it makes
/// is above the limits.
fn sheet_cells(
    book: &mut Workbook,
    name: &str,
    id: Uuid,
    limits: &TableLimits,
    budget: &mut u64,
) -> Result<Vec<SheetCell>> {
    let max_cells = limits.max_sheet_cells;
    let read = book.raw_cells(name, max_cells, budget);
    match read.map_err(|e| Error::read(id, e))? {
        RawCells::Cells(cells) if used_area(&cells) <= u64::from(max_cells) => Ok(cells),
        RawCells::TooMuchText => Err(Error::TooLarge {
            limit: limits.max_csv_bytes,
        }),
        _ => Err(Error::SheetTooLarge { max_cells }),
    }
}

/// The file of the sheet `name`, the `position`-th of `total`.
fn csv_file_name(position: usize, total: usize, name: &str) -> OsString {
    let invalid = |c: char| c.is_control() || "/\\:*?\"<>|".contains(c);
    let name: String = name
        .chars()
        .map(|c| if invalid(c) { '_' } else { c })
        .collect();
    format!("{} {name}.csv", number(position, total)).into()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::super::Converted;
    use super::super::tests::cancelling_at;
    use super::*;
    use crate::documents::Format;
    use crate::documents::test_docs::write_doc;
    use crate::paths::RelativePath;
    use crate::sheets::test_books::{XlsxSheet, row, sheet, text, xlsx};
    use crate::tables::TableLimits;
    use crate::workspace::test_env::TestEnv;

    fn convert(workspace: &Workspace, name: &str, bytes: &[u8]) -> Result<super::super::Converted> {
        let path = write_doc(workspace, name, bytes);
        let id = workspace.index_file(&path).unwrap().unwrap().id;
        workspace.convert_output(id, Format::Csv, None, &Control::silent())
    }

    fn names_in(workspace: &Workspace, dir: &str) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(workspace.root().join(dir))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn workbook_with_one_sheet_creates_folder_with_one_csv() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let data = row(1, &[text("A1", "Ana")]);

        let converted = convert(
            &workspace,
            "Planilha.xlsx",
            &xlsx(&[sheet("Vendas", &data)]),
        )
        .unwrap();

        assert_eq!(converted.folder.unwrap().display(), "Planilha");
        assert_eq!(names_in(&workspace, "Planilha"), ["01 Vendas.csv"]);
    }

    #[test]
    fn every_sheet_becomes_a_csv_in_workbook_order() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let book = xlsx(&[sheet("Vendas", ""), sheet("Custos", ""), sheet("Total", "")]);

        convert(&workspace, "Planilha.xlsx", &book).unwrap();

        let expected = ["01 Vendas.csv", "02 Custos.csv", "03 Total.csv"];
        assert_eq!(names_in(&workspace, "Planilha"), expected);
    }

    fn sheet_in<'a>(name: &'a str, state: Option<&'a str>, chart: bool) -> XlsxSheet<'a> {
        XlsxSheet {
            name,
            state,
            chart,
            data: "",
        }
    }

    #[test]
    fn hidden_sheets_are_included() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let sheets = [
            sheet_in("Visível", None, false),
            sheet_in("Oculta", Some("hidden"), false),
            sheet_in("Muito", Some("veryHidden"), false),
        ];

        convert(&workspace, "Planilha.xlsx", &xlsx(&sheets)).unwrap();

        let expected = ["01 Visível.csv", "02 Oculta.csv", "03 Muito.csv"];
        assert_eq!(names_in(&workspace, "Planilha"), expected);
    }

    #[test]
    fn chart_sheets_are_skipped() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let sheets = [
            sheet_in("Vendas", None, false),
            sheet_in("Gráfico", None, true),
            sheet_in("Custos", None, false),
        ];

        convert(&workspace, "Planilha.xlsx", &xlsx(&sheets)).unwrap();

        let expected = ["01 Vendas.csv", "02 Custos.csv"];
        assert_eq!(names_in(&workspace, "Planilha"), expected);
    }

    #[test]
    fn csv_file_name_replaces_invalid_characters() {
        let name = csv_file_name(1, 3, "a/b\\c:d*e?f\"g<h>i|j\u{7}k");

        assert_eq!(name, "01 a_b_c_d_e_f_g_h_i_j_k.csv");
    }

    #[test]
    fn formula_cell_writes_cached_value() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let data = row(1, &[r#"<c r="A1"><f>1+1</f><v>2</v></c>"#.to_string()]);

        convert(&workspace, "Planilha.xlsx", &xlsx(&[sheet("Dados", &data)])).unwrap();

        let csv = fs::read_to_string(workspace.root().join("Planilha/01 Dados.csv")).unwrap();
        assert_eq!(csv, "\u{feff}2\r\n");
    }

    /// Limits with `change` applied, for the conversions of `workspace`.
    fn use_limits(workspace: &Workspace, change: impl FnOnce(&mut TableLimits)) {
        let mut limits = workspace.tables.limits();
        change(&mut limits);
        workspace.tables.use_limits(limits);
    }

    #[test]
    fn sheet_above_cell_limit_fails_whole_conversion_with_sheet_too_large() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        use_limits(&workspace, |limits| limits.max_sheet_cells = 2);
        let small = row(1, &[text("A1", "a")]);
        let big = row(1, &[text("A1", "a"), text("B1", "b"), text("C1", "c")]);
        let book = xlsx(&[sheet("Pequena", &small), sheet("Grande", &big)]);

        let result = convert(&workspace, "Planilha.xlsx", &book);

        assert!(matches!(result, Err(Error::SheetTooLarge { max_cells: 2 })));
        assert!(!workspace.root().join("Planilha").exists());
        assert!(fs::read_dir(workspace.tmp_dir()).unwrap().next().is_none());
    }

    const PROTECTED: &[u8] = include_bytes!("../../tests/fixtures/xlsx/protegido.xlsx");

    fn convert_with_password(workspace: &Workspace, password: Option<&str>) -> Result<Converted> {
        let path = write_doc(workspace, "Protegida.xlsx", PROTECTED);
        let id = workspace.index_file(&path).unwrap().unwrap().id;
        workspace.convert_output(id, Format::Csv, password, &Control::silent())
    }

    #[test]
    fn protected_xlsx_fails_with_password_required() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        let result = convert_with_password(&workspace, None);

        assert!(matches!(result, Err(Error::PasswordRequired(_))));
        assert!(!workspace.root().join("Protegida").exists());
    }

    #[test]
    fn protected_xlsx_converts_with_password() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        convert_with_password(&workspace, Some("folio123")).unwrap();

        let files = names_in(&workspace, "Protegida");
        let csv = fs::read_to_string(workspace.root().join("Protegida").join(&files[0])).unwrap();
        assert!(csv.starts_with("\u{feff}Nome,Cidade\r\n"));
    }

    /// The id of the document the file `name` was converted from.
    fn source_of(workspace: &Workspace, name: &str) -> uuid::Uuid {
        let path = RelativePath::from_bytes(name).unwrap();
        let file = workspace.index_file(&path).unwrap().unwrap();
        let link = workspace.converted_from(file.id).unwrap().unwrap();
        link.document.id
    }

    #[test]
    fn converting_xlsx_to_csv_records_converted_to_for_every_file() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let book = xlsx(&[
            sheet("Vendas", &row(1, &[text("A1", "a")])),
            sheet("Custos", ""),
        ]);
        let path = write_doc(&workspace, "Planilha.xlsx", &book);
        let id = workspace.index_file(&path).unwrap().unwrap().id;

        let converted = workspace
            .convert_output(id, Format::Csv, None, &Control::silent())
            .unwrap();

        assert_eq!(converted.folder.unwrap().display(), "Planilha");
        let names = ["Planilha/01 Vendas.csv", "Planilha/02 Custos.csv"];
        let sources = names.map(|name| source_of(&workspace, name));
        assert_eq!(sources, [id; 2]);
    }

    #[test]
    fn sparse_sheet_with_huge_rectangle_fails_with_sheet_too_large() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        use_limits(&workspace, |limits| limits.max_sheet_cells = 100);
        let data = row(1, &[text("A1", "a")]) + &row(100, &[text("Z100", "z")]);
        let book = xlsx(&[sheet("Esparsa", &data)]);

        let result = convert(&workspace, "Planilha.xlsx", &book);

        assert!(matches!(
            result,
            Err(Error::SheetTooLarge { max_cells: 100 })
        ));
        assert!(!workspace.root().join("Planilha").exists());
    }

    #[test]
    fn repeated_shared_string_beyond_output_limit_fails() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        use_limits(&workspace, |limits| limits.max_csv_bytes = 20);
        let cells = ["A1", "B1", "C1"].map(|at| text(at, "0123456789"));
        let book = xlsx(&[sheet("Repetida", &row(1, &cells))]);

        let result = convert(&workspace, "Planilha.xlsx", &book);

        assert!(matches!(result, Err(Error::TooLarge { limit: 20 })));
        assert!(!workspace.root().join("Planilha").exists());
    }

    #[test]
    fn cancel_between_sheets_publishes_nothing() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let book = xlsx(&[
            sheet("Vendas", &row(1, &[text("A1", "a")])),
            sheet("Custos", ""),
        ]);
        let path = write_doc(&workspace, "Planilha.xlsx", &book);
        let id = workspace.index_file(&path).unwrap().unwrap().id;
        let control = cancelling_at(Stage::Writing);

        let result = workspace.convert_output(id, Format::Csv, None, &control);

        assert!(matches!(result, Err(Error::ConversionCancelled(got)) if got == id));
        assert!(!workspace.root().join("Planilha").exists());
    }
}
