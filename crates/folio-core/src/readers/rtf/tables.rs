//! The tables of an RTF (spec 15): `\cell` ends a cell, `\row` a row, and
//! rows in a row make one table.

use crate::model::{Block, Inline};
use crate::readers::merge_inlines;

type Cell = Vec<Inline>;

/// The table being read.
#[derive(Debug, Default)]
pub struct Table {
    cell: Cell,
    row: Vec<Cell>,
    rows: Vec<Vec<Cell>>,
    /// Whether each cell of the row being defined is merged into another.
    merged: Vec<bool>,
    /// Whether the next `\cellxN` defines a merged cell.
    merging: bool,
}

impl Table {
    /// A paragraph of the cell: joined to the ones before by a line break.
    pub fn paragraph(&mut self, inlines: Vec<Inline>) {
        if inlines.is_empty() {
            return;
        }
        if !self.cell.is_empty() {
            self.cell.push(Inline::LineBreak);
        }
        self.cell.extend(inlines);
    }

    /// `\trowd`: a row is defined from scratch.
    pub fn define_row(&mut self) {
        self.merged.clear();
        self.merging = false;
    }

    /// `\clmrg` or `\clvmrg`: the next cell is merged into another.
    pub fn merge_next(&mut self) {
        self.merging = true;
    }

    /// `\cellxN`: a cell is defined.
    pub fn define_cell(&mut self) {
        self.merged.push(std::mem::take(&mut self.merging));
    }

    /// `\cell`, after the last paragraph of the cell; a merged cell is
    /// empty.
    pub fn end_cell(&mut self) {
        let cell = merge_inlines(std::mem::take(&mut self.cell));
        let merged = self.merged.get(self.row.len()).copied().unwrap_or(false);
        self.row.push(if merged { Vec::new() } else { cell });
    }

    /// `\row`.
    pub fn end_row(&mut self) {
        let row = std::mem::take(&mut self.row);
        if !row.is_empty() {
            self.rows.push(row);
        }
    }

    /// The table read so far, if it has rows; the reading starts over.
    pub fn take(&mut self) -> Option<Block> {
        let rows = std::mem::take(&mut self.rows);
        (!rows.is_empty()).then_some(Block::Table { rows })
    }
}
