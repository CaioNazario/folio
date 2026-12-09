//! Reading CSV and TSV tables in pieces (spec 12).

use folio_core::tables::{TableInfo, TableRows};
use tauri::State;
use uuid::Uuid;

use super::{CommandResult, with_workspace};
use crate::state::AppState;

/// Opens a table: its columns, header and first rows, and starts counting
/// its rows in the background.
#[tauri::command]
pub fn open_table(state: State<'_, AppState>, id: Uuid) -> CommandResult<TableInfo> {
    with_workspace(&state, |workspace| workspace.open_table(id))
}

/// `count` data rows from data row `start`, as far as the counting got.
#[tauri::command]
pub fn table_rows(
    state: State<'_, AppState>,
    id: Uuid,
    start: u32,
    count: u32,
) -> CommandResult<TableRows> {
    with_workspace(&state, |workspace| workspace.table_rows(id, start, count))
}

/// Says whether the first row is a header; the choice is kept per document.
#[tauri::command]
pub fn set_table_header(
    state: State<'_, AppState>,
    id: Uuid,
    has_header: bool,
) -> CommandResult<TableInfo> {
    with_workspace(&state, |workspace| {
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
