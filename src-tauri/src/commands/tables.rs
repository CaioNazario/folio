//! Reading tables in pieces: CSV and TSV, and the sheets of XLSX and ODS
//! spreadsheets (spec 12).

use folio_core::tables::{TableInfo, TableRows};
use tauri::State;
use uuid::Uuid;

use super::{CommandResult, with_workspace};
use crate::state::AppState;

/// Opens a table: its columns, header and first rows, and starts counting
/// its rows in the background. A spreadsheet opens on `sheet`, or on the
/// sheet it shows first; a protected XLSX is decrypted with `password`,
/// kept only in memory while it is open.
#[tauri::command]
pub fn open_table(
    state: State<'_, AppState>,
    id: Uuid,
    sheet: Option<u32>,
    password: Option<String>,
) -> CommandResult<TableInfo> {
    with_workspace(&state, |workspace| match (sheet, password) {
        (None, None) => workspace.open_table(id),
        (sheet, password) => workspace.open_table_as(id, sheet, password.as_deref()),
    })
}

/// `count` data rows from data row `start`, as far as the counting got; of
/// sheet `sheet` of a spreadsheet, or of the loaded one.
#[tauri::command]
pub fn table_rows(
    state: State<'_, AppState>,
    id: Uuid,
    sheet: Option<u32>,
    start: u32,
    count: u32,
) -> CommandResult<TableRows> {
    with_workspace(&state, |workspace| match sheet {
        Some(sheet) => workspace.table_sheet_rows(id, sheet, start, count),
        None => workspace.table_rows(id, start, count),
    })
}

/// Says whether the first row is a header; the choice is kept per document,
/// and per sheet of a spreadsheet (`sheet`, or the loaded one).
#[tauri::command]
pub fn set_table_header(
    state: State<'_, AppState>,
    id: Uuid,
    sheet: Option<u32>,
    has_header: bool,
) -> CommandResult<TableInfo> {
    with_workspace(&state, |workspace| {
        if let Some(sheet) = sheet {
            workspace.open_table_sheet(id, sheet)?;
        }
        workspace.set_table_header(id, has_header)
    })
}

/// Closes a table: the counting stops and the index is dropped.
#[tauri::command]
pub fn close_table(state: State<'_, AppState>, id: Uuid) -> CommandResult<()> {
    with_workspace(&state, |workspace| {
        workspace.close_table(id);
        Ok(())
    })
}
