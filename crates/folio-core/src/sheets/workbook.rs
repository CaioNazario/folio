//! A workbook open in memory: its sheets and their cells.

use std::io::Cursor;

use calamine::{Data, Ods, Reader, Sheet, SheetType, SheetVisible, Xlsx};

use crate::documents::Format;
use crate::readers::ReadError;

use super::{Grid, SheetInfo};
use crate::tables::TableLimits;

type Bytes = Cursor<Vec<u8>>;

enum Book {
    Xlsx(Box<Xlsx<Bytes>>),
    Ods(Box<Ods<Bytes>>),
}

/// An XLSX or ODS read from its bytes.
pub struct Workbook {
    book: Book,
}

impl Workbook {
    /// Opens the workbook in `bytes`, of `format` (XLSX or ODS).
    pub fn open(bytes: Vec<u8>, format: Format) -> Result<Self, ReadError> {
        let bytes = Cursor::new(bytes);
        let book = match format {
            Format::Ods => Book::Ods(Box::new(Ods::new(bytes).map_err(failed)?)),
            _ => Book::Xlsx(Box::new(Xlsx::new(bytes).map_err(failed)?)),
        };
        Ok(Self { book })
    }

    /// The sheets shown as tabs, in the order of the workbook.
    pub fn sheets(&self) -> Vec<SheetInfo> {
        let numbered = (1..).zip(self.metadata());
        let info = |(number, sheet): (u32, &Sheet)| SheetInfo {
            number,
            name: sheet.name.clone(),
        };
        let shown = numbered.filter(|(_, sheet)| is_shown(sheet));
        shown.map(info).collect()
    }

    /// The cells of the sheet `number`, from 1.
    pub fn load(&mut self, number: u32, limits: TableLimits) -> Result<Grid, ReadError> {
        let name = self.name_of(number)?;
        let mut grid = Grid::default();
        match &mut self.book {
            Book::Xlsx(book) => load_xlsx(book, &name, &mut grid, limits)?,
            Book::Ods(book) => load_ods(book, &name, &mut grid, limits)?,
        }
        Ok(grid)
    }

    /// The name of the sheet `number`, which must hold cells.
    fn name_of(&self, number: u32) -> Result<String, ReadError> {
        let index = usize::try_from(number).ok().and_then(|n| n.checked_sub(1));
        let sheet = index.and_then(|i| self.metadata().get(i));
        let sheet = sheet.filter(|sheet| sheet.typ == SheetType::WorkSheet);
        let sheet = sheet.ok_or_else(|| failed(format!("no sheet {number}")))?;
        Ok(sheet.name.clone())
    }

    /// The sheet a workbook opens on (spec 12, "Abas").
    pub fn first_sheet(&self) -> Option<u32> {
        let numbered = || (1..).zip(self.metadata());
        let first_shown = numbered().find(|(_, sheet)| is_shown(sheet));
        // A workbook whose sheets are all hidden opens the first of them.
        let first_cells = || numbered().find(|(_, sheet)| sheet.typ == SheetType::WorkSheet);
        first_shown.or_else(first_cells).map(|(number, _)| number)
    }

    /// Every sheet of the workbook, in order.
    fn metadata(&self) -> &[Sheet] {
        match &self.book {
            Book::Xlsx(book) => book.sheets_metadata(),
            Book::Ods(book) => book.sheets_metadata(),
        }
    }
}

/// Puts the cells of the XLSX sheet `name` in `grid`, read one at a time.
fn load_xlsx(
    book: &mut Xlsx<Bytes>,
    name: &str,
    grid: &mut Grid,
    limits: TableLimits,
) -> Result<(), ReadError> {
    let mut cells = book.worksheet_cells_reader(name).map_err(failed)?;
    while let Some(cell) = cells.next_cell().map_err(failed)? {
        let (row, column) = cell.get_position();
        grid.put(row, column, &Data::from(cell.get_value().clone()), limits);
        if grid.cells() > limits.max_sheet_cells {
            *grid = Grid::too_large();
            return Ok(());
        }
    }
    Ok(())
}

/// Puts the cells of the ODS sheet `name` in `grid`; `calamine` already
/// holds every sheet of an ODS.
fn load_ods(
    book: &mut Ods<Bytes>,
    name: &str,
    grid: &mut Grid,
    limits: TableLimits,
) -> Result<(), ReadError> {
    let range = book.worksheet_range(name).map_err(failed)?;
    let (top, left) = range.start().unwrap_or_default();
    for (row, column, value) in range.used_cells() {
        grid.put(top + row as u32, left + column as u32, value, limits);
    }
    Ok(())
}

/// A visible sheet of cells: hidden sheets and chart or dialog sheets are
/// not tabs.
fn is_shown(sheet: &Sheet) -> bool {
    sheet.visible == SheetVisible::Visible && sheet.typ == SheetType::WorkSheet
}

fn failed(error: impl std::fmt::Display) -> ReadError {
    ReadError::Failed(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheets::test_books::{XlsxSheet, ods, ods_table, sheet, xlsx};

    fn info(number: u32, name: &str) -> SheetInfo {
        SheetInfo {
            number,
            name: name.to_string(),
        }
    }

    #[test]
    fn xlsx_sheets_are_listed_in_workbook_order() {
        let bytes = xlsx(&[
            sheet("Janeiro", ""),
            sheet("Fevereiro", ""),
            sheet("Março", ""),
        ]);

        let workbook = Workbook::open(bytes, Format::Xlsx).unwrap();

        assert_eq!(
            workbook.sheets(),
            [info(1, "Janeiro"), info(2, "Fevereiro"), info(3, "Março")]
        );
    }

    #[test]
    fn hidden_and_very_hidden_xlsx_sheets_are_not_listed() {
        let hidden = |name, state| XlsxSheet {
            state: Some(state),
            ..sheet(name, "")
        };
        let sheets = [
            hidden("Rascunho", "hidden"),
            sheet("Dados", ""),
            hidden("Macros", "veryHidden"),
        ];

        let workbook = Workbook::open(xlsx(&sheets), Format::Xlsx).unwrap();

        assert_eq!(workbook.sheets(), [info(2, "Dados")]);
    }

    #[test]
    fn chart_sheets_are_not_listed() {
        let chart = XlsxSheet {
            chart: true,
            ..sheet("Gráfico", "")
        };

        let workbook = Workbook::open(xlsx(&[chart, sheet("Dados", "")]), Format::Xlsx).unwrap();

        assert_eq!(workbook.sheets(), [info(2, "Dados")]);
    }

    #[test]
    fn ods_hidden_sheets_are_not_listed() {
        let tables = [
            ods_table("Oculta", true, ""),
            ods_table("Visível", false, ""),
        ];

        let workbook = Workbook::open(ods(&tables.concat()), Format::Ods).unwrap();

        assert_eq!(workbook.sheets(), [info(2, "Visível")]);
    }

    #[test]
    fn workbook_opens_its_first_visible_sheet() {
        let hidden = XlsxSheet {
            state: Some("hidden"),
            ..sheet("Rascunho", "")
        };

        let workbook = Workbook::open(xlsx(&[hidden, sheet("Dados", "")]), Format::Xlsx).unwrap();

        assert_eq!(workbook.first_sheet(), Some(2));
    }

    #[test]
    fn workbook_with_only_hidden_sheets_opens_the_first_one() {
        let hidden = |name| XlsxSheet {
            state: Some("hidden"),
            ..sheet(name, "")
        };
        let chart = XlsxSheet {
            chart: true,
            ..sheet("Gráfico", "")
        };
        let sheets = [chart, hidden("Rascunho"), hidden("Notas")];

        let workbook = Workbook::open(xlsx(&sheets), Format::Xlsx).unwrap();

        assert_eq!(workbook.first_sheet(), Some(2));
    }
}
