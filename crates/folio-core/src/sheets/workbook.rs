//! A workbook open in memory: its sheets and their cells.

use std::io::Cursor;
use std::sync::Arc;

use calamine::{Data, DataRef, Ods, Reader, Sheet, SheetType, SheetVisible, Xlsx};

use crate::documents::Format;
use crate::readers::ReadError;
use crate::writers::SheetCell;

use super::xlsx_look::{self, SheetAppearance};
use super::xlsx_plain::without_styles;
use super::{Grid, SheetInfo};
use crate::tables::TableLimits;

/// The bytes of the file, which `calamine` and the look of an XLSX both read.
#[derive(Clone)]
struct Shared(Arc<Vec<u8>>);

impl AsRef<[u8]> for Shared {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

type Bytes = Cursor<Shared>;

enum Book {
    Xlsx(Box<Xlsx<Bytes>>),
    Ods(Box<Ods<Bytes>>),
}

/// An XLSX or ODS read from its bytes.
pub struct Workbook {
    book: Book,
    bytes: Shared,
}

impl Workbook {
    /// Opens the workbook in `bytes`, of `format` (XLSX or ODS).
    pub fn open(bytes: Vec<u8>, format: Format) -> Result<Self, ReadError> {
        let bytes = Shared(Arc::new(bytes));
        let book = match format {
            Format::Ods => Book::Ods(Box::new(
                Ods::new(Cursor::new(bytes.clone())).map_err(failed)?,
            )),
            _ => return Self::open_xlsx(bytes),
        };
        Ok(Self { book, bytes })
    }

    /// Opens the XLSX in `bytes`; one whose `styles.xml` `calamine` cannot
    /// read opens without it.
    fn open_xlsx(bytes: Shared) -> Result<Self, ReadError> {
        let book = match Xlsx::new(Cursor::new(bytes.clone())) {
            Ok(book) => {
                return Ok(Self {
                    book: Book::Xlsx(Box::new(book)),
                    bytes,
                });
            }
            Err(error) => error,
        };
        let plain = without_styles(bytes.as_ref()).map(|plain| Shared(Arc::new(plain)));
        let retried = plain.and_then(|plain| {
            let book = Xlsx::new(Cursor::new(plain.clone())).ok()?;
            Some(Self {
                book: Book::Xlsx(Box::new(book)),
                bytes: plain,
            })
        });
        retried.ok_or_else(|| failed(book))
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
            Book::Xlsx(book) => {
                let mut look = xlsx_look::read(self.bytes.as_ref(), number).unwrap_or_default();
                load_xlsx(book, &name, &mut grid, &mut look, limits)?;
                if !grid.is_too_large() {
                    grid.apply_appearance(look);
                }
            }
            Book::Ods(book) => load_ods(book, &name, &mut grid, limits)?,
        }
        Ok(grid)
    }

    /// The names of the sheets that hold cells, in the order of the workbook.
    pub fn cell_sheet_names(&self) -> Vec<String> {
        let with_cells = self
            .metadata()
            .iter()
            .filter(|s| s.typ == SheetType::WorkSheet);
        with_cells.map(|sheet| sheet.name.clone()).collect()
    }

    /// The cells with a value of the sheet `name`, as `calamine` reads them
    /// (not cut, not formatted), in the order of the file. The reading stops
    /// at more than `max_cells` cells, or when the text of the cells goes
    /// past what is left of `text_budget`, which it spends.
    pub fn raw_cells(
        &mut self,
        name: &str,
        max_cells: u32,
        text_budget: &mut u64,
    ) -> Result<RawCells, ReadError> {
        let Book::Xlsx(book) = &mut self.book else {
            return Err(failed("only an XLSX gives its raw cells"));
        };
        let mut reader = book.worksheet_cells_reader(name).map_err(failed)?;
        let mut cells = Vec::new();
        while let Some(cell) = reader.next_cell().map_err(failed)? {
            let (row, column) = cell.get_position();
            let value = cell.get_value();
            if *value == DataRef::Empty {
                continue;
            }
            if let Some(refused) = refusal(cells.len(), max_cells, value, text_budget) {
                return Ok(refused);
            }
            cells.push((row, column, Data::from(value.clone())));
        }
        Ok(RawCells::Cells(cells))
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
    look: &mut SheetAppearance,
    limits: TableLimits,
) -> Result<(), ReadError> {
    let mut cells = book.worksheet_cells_reader(name).map_err(failed)?;
    while let Some((cell, format)) = cells.next_cell_with_style_id().map_err(failed)? {
        let (row, column) = cell.get_position();
        let value = Data::from(cell.get_value().clone());
        let style = look.style_index(format, value != Data::Empty, limits.max_sheet_cells);
        grid.put_styled(row, column, &value, limits, style);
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

/// The cells of a sheet read by [`Workbook::raw_cells`], or why it did not
/// read them.
pub enum RawCells {
    Cells(Vec<SheetCell>),
    TooManyCells,
    TooMuchText,
}

/// Why the cell `value`, after `count` cells, is not read: too many cells, or
/// its text past the `text_budget`, which it otherwise spends.
fn refusal(
    count: usize,
    max_cells: u32,
    value: &DataRef<'_>,
    budget: &mut u64,
) -> Option<RawCells> {
    if count >= max_cells as usize {
        return Some(RawCells::TooManyCells);
    }
    let spent = text_len(value) as u64;
    if spent > *budget {
        return Some(RawCells::TooMuchText);
    }
    *budget -= spent;
    None
}

/// The bytes of text `value` holds.
fn text_len(value: &DataRef<'_>) -> usize {
    match value {
        DataRef::String(text) => text.len(),
        DataRef::SharedString(text) => text.len(),
        _ => 0,
    }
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
