//! A spreadsheet open in the workspace: its workbook in memory and the
//! sheet loaded from it (spec 12, "Leitura").

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::{Grid, Workbook};
use crate::documents::file_facts::FileFacts;

/// An open spreadsheet.
pub struct SheetSession {
    pub path: PathBuf,
    /// What the file was like when it was opened.
    pub facts: FileFacts,
    state: Mutex<SheetState>,
}

/// The workbook, which holds the only copy of the file's bytes, and the
/// sheet loaded from it.
pub struct SheetState {
    pub workbook: Workbook,
    pub view: SheetView,
}

/// A sheet loaded from a workbook.
pub struct SheetView {
    /// The sheet, by its number in the workbook.
    pub sheet: u32,
    pub grid: Grid,
    pub has_header: bool,
    /// The header choice came from the guess, not from the user.
    pub header_guessed: bool,
}

impl SheetSession {
    pub fn new(path: PathBuf, facts: FileFacts, state: SheetState) -> Self {
        Self {
            path,
            facts,
            state: Mutex::new(state),
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, SheetState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
