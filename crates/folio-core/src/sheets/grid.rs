//! The cells of a loaded sheet, kept sparse: only the cells with a value.

use std::collections::BTreeMap;

use calamine::Data;

use super::SheetLook;
use super::cells::cell_of;
use super::xlsx_layout::ColumnRun;
use super::xlsx_look::SheetAppearance;
use crate::tables::{CellKind, TableCell, TableLimits, looks_like_header};

/// A sheet's cells, by row and column from 0, with the grid starting at A1.
#[derive(Debug, Default)]
pub struct Grid {
    rows: BTreeMap<u32, Vec<(u32, TableCell)>>,
    width: u32,
    cells: u32,
    too_large: bool,
    look: Option<SheetLook>,
    has_tables: bool,
}

/// The width of each of `count` columns, from the `runs` of the file. A
/// column takes the width of the first run that reaches it: the one that
/// starts first, and the first in the file among those that start together.
/// Each column is written once, however many runs overlap.
fn widths_of(runs: &[ColumnRun], count: u32) -> Vec<Option<f32>> {
    let mut sorted = runs.to_vec();
    sorted.sort_by_key(|&(min, _, _)| min);
    let mut widths = vec![None; count as usize];
    let mut filled = 0;
    for (min, max, width) in sorted {
        let from = (min.saturating_sub(1).min(count) as usize).max(filled);
        let to = max.min(count) as usize;
        if let Some(columns) = widths.get_mut(from..to) {
            columns.fill(Some(width));
            filled = to;
        }
    }
    widths
}

impl Grid {
    /// Keeps the value at `row` and `column`, from 0; an empty value is not
    /// a cell.
    pub fn put(&mut self, row: u32, column: u32, value: &Data, limits: TableLimits) {
        self.put_styled(row, column, value, limits, None);
    }

    pub(super) fn put_styled(
        &mut self,
        row: u32,
        column: u32,
        value: &Data,
        limits: TableLimits,
        style: Option<u32>,
    ) {
        let Some(mut cell) = cell_of(value, limits.max_field_bytes) else {
            return;
        };
        cell.style = style;
        self.width = self.width.max(column + 1);
        self.cells += 1;
        self.rows.entry(row).or_default().push((column, cell));
    }

    /// The cells with a value.
    pub fn cells(&self) -> u32 {
        self.cells
    }

    /// An empty grid standing for a sheet above the cell limit.
    pub fn too_large() -> Self {
        Self {
            too_large: true,
            ..Self::default()
        }
    }

    /// The look of the sheet: cell styles, column widths and the header rows
    /// of its Excel tables; none when it has none of them.
    pub fn look(&self) -> Option<SheetLook> {
        self.look.clone()
    }

    /// Adds sheet metadata and discards cell styles if the style limit was reached.
    pub(super) fn apply_appearance(&mut self, appearance: SheetAppearance) {
        if appearance.style_limit_exceeded {
            for (_, cell) in self.rows.values_mut().flatten() {
                cell.style = None;
            }
        }
        self.has_tables = appearance.tables > 0;
        let widths = widths_of(&appearance.layout.runs, self.width);
        let colored = !appearance.palette.is_empty();
        let default_width = appearance.layout.default_width;
        let sized = default_width.is_some() || widths.iter().any(Option::is_some);
        let headed = !appearance.header_rows.is_empty();
        self.look = (colored || sized || headed).then_some(SheetLook {
            styles: appearance.palette,
            widths,
            default_width,
            header_rows: appearance.header_rows,
        });
    }

    /// The sheet was above the cell limit: it has no cells.
    pub fn is_too_large(&self) -> bool {
        self.too_large
    }

    /// The columns of the grid: from A to the last one with a value.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The rows of the grid: from row 1 to the last one with a value.
    pub fn height(&self) -> u32 {
        self.rows.last_key_value().map_or(0, |(row, _)| row + 1)
    }

    /// Whether the first row reads as the names of the columns (spec 12,
    /// "Cabeçalho").
    pub fn looks_like_header(&self) -> bool {
        let Some(first) = self.rows(0, 1).pop() else {
            return false;
        };
        // A number, date or boolean cell is data, whatever its text.
        if first.iter().any(|cell| cell.kind != CellKind::Text) {
            return false;
        }
        let texts: Vec<String> = first.into_iter().map(|cell| cell.text).collect();
        looks_like_header(&texts)
    }

    /// Whether the first row is the header when the user has not said:
    /// a sheet with Excel tables says it by its tables, any other by what
    /// its first row holds (spec 12, "Cabeçalho").
    pub fn guess_header(&self) -> bool {
        if !self.has_tables {
            return self.looks_like_header();
        }
        let look = self.look.as_ref();
        look.is_some_and(|look| look.header_rows.contains(&1))
    }

    /// `count` rows from row `start`, each as wide as the grid; none past
    /// the last row.
    pub fn rows(&self, start: u32, count: u32) -> Vec<Vec<TableCell>> {
        let end = start.saturating_add(count).min(self.height());
        (start..end).map(|row| self.row(row)).collect()
    }

    fn row(&self, row: u32) -> Vec<TableCell> {
        let mut cells = vec![TableCell::default(); self.width as usize];
        for (column, cell) in self.rows.get(&row).into_iter().flatten() {
            cells[*column as usize] = cell.clone();
        }
        cells
    }
}

#[cfg(test)]
mod tests {
    use crate::documents::Format;
    use crate::sheets::test_books::{number, row, sheet, text, xlsx};
    use crate::sheets::{Grid, Workbook};
    use crate::tables::TableLimits;

    /// The grid of the only sheet of an XLSX whose `<sheetData>` is `data`.
    fn grid_of(data: &str) -> Grid {
        let mut workbook = Workbook::open(xlsx(&[sheet("Dados", data)]), Format::Xlsx).unwrap();
        workbook.load(1, TableLimits::default()).unwrap()
    }

    /// The texts of every row of `grid`.
    fn texts(grid: &Grid) -> Vec<Vec<String>> {
        let rows = grid.rows(0, grid.height());
        let text = |row: Vec<_>| {
            row.into_iter()
                .map(|c: crate::tables::TableCell| c.text)
                .collect()
        };
        rows.into_iter().map(text).collect()
    }

    #[test]
    fn grid_starts_at_a1_with_leading_empty_rows_and_columns() {
        let grid = grid_of(&row(3, &[text("C3", "x")]));

        assert_eq!(grid.height(), 3);
        assert_eq!(texts(&grid), [["", "", ""], ["", "", ""], ["", "", "x"]]);
    }

    #[test]
    fn empty_rows_between_values_are_kept() {
        let data = [row(1, &[text("A1", "a")]), row(3, &[text("A3", "b")])].concat();

        assert_eq!(texts(&grid_of(&data)), [["a"], [""], ["b"]]);
    }

    #[test]
    fn columns_end_at_the_last_column_with_a_value() {
        let data = [row(1, &[text("A1", "a")]), row(2, &[number("D2", "4")])].concat();

        assert_eq!(
            texts(&grid_of(&data)),
            [["a", "", "", ""], ["", "", "", "4"]]
        );
    }

    #[test]
    fn formatting_only_cells_do_not_extend_the_grid() {
        let styled = [r#"<c r="Z9" s="0"/>"#.to_string()];
        let data = [row(1, &[text("A1", "a")]), row(9, &styled)].concat();

        assert_eq!(texts(&grid_of(&data)), [["a"]]);
    }

    #[test]
    fn empty_sheet_has_no_rows() {
        let grid = grid_of("");

        assert_eq!(grid.height(), 0);
        assert!(grid.rows(0, 10).is_empty());
    }

    #[test]
    fn sheet_header_is_guessed_from_its_first_row() {
        let names = row(1, &[text("A1", "Nome"), text("B1", "Cidade")]);
        let values = row(2, &[text("A2", "Ana"), text("B2", "Recife")]);
        let gap = row(1, &[text("B1", "Cidade")]);

        assert!(grid_of(&[names, values.clone()].concat()).looks_like_header());
        assert!(!grid_of(&[gap, values].concat()).looks_like_header());
    }

    #[test]
    fn typed_first_row_cell_makes_the_sheet_headerless() {
        // `true` would pass for a name as text; as a boolean cell it is data.
        let first = row(
            1,
            &[
                text("A1", "Pago"),
                r#"<c r="B1" t="b"><v>1</v></c>"#.to_string(),
            ],
        );

        assert!(!grid_of(&first).looks_like_header());
    }
}
