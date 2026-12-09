//! Commands of the Folio trash (spec 11).

use folio_core::folio_trash::TrashItem;
use tauri::{AppHandle, State};
use uuid::Uuid;

use super::inbox::inbox_dir;
use super::{CommandResult, with_workspace};
use crate::state::AppState;

/// The items in the trash, the most recently deleted first.
#[tauri::command]
pub fn list_trash(state: State<'_, AppState>) -> CommandResult<Vec<TrashItem>> {
    with_workspace(&state, |workspace| workspace.list_trash())
}

/// Deletes everything in the trash for good (spec 11): the only deliberate
/// permanent deletion. The UI asks for confirmation first.
#[tauri::command]
pub fn empty_trash(state: State<'_, AppState>) -> CommandResult<u64> {
    with_workspace(&state, |workspace| workspace.empty_trash())
}

/// Puts the trash item `id` back where it was. A file of the inbox goes
/// back to the inbox folder.
#[tauri::command]
pub fn restore_from_trash(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Uuid,
) -> CommandResult<()> {
    let inbox = inbox_dir(&app, &state).ok();
    with_workspace(&state, |workspace| {
        workspace.restore_from_trash(id, inbox.as_deref())
    })
}
