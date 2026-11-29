//! Renaming and trashing documents (spec 04, "Operações"; Design spec 05).

use folio_core::documents::Document;
use tauri::State;
use uuid::Uuid;

use super::{CommandResult, with_workspace};
use crate::state::AppState;

/// Renames the document `id` to `new_stem`, keeping its extension, and
/// returns it as indexed.
#[tauri::command]
pub fn rename_document(
    state: State<'_, AppState>,
    id: Uuid,
    new_stem: String,
) -> CommandResult<Document> {
    with_workspace(&state, |workspace| workspace.rename_document(id, &new_stem))
}

/// Sends the document `id` to the system trash (spec 01).
#[tauri::command]
pub fn trash_document(state: State<'_, AppState>, id: Uuid) -> CommandResult<()> {
    with_workspace(&state, |workspace| workspace.trash_document(id))
}
