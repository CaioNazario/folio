//! Renaming and trashing documents (spec 04, "Operações"; Design spec 05).

use folio_core::documents::Document;
use folio_core::paths::RelativePath;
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

/// Moves the document `id` into the project or folder `parent` (the root
/// for `null`), with a suffix when the name is taken there (spec 04);
/// `null` when it was already there, which a drop leaves as it is (spec 10).
#[tauri::command]
pub fn move_document(
    state: State<'_, AppState>,
    id: Uuid,
    parent: Option<RelativePath>,
) -> CommandResult<Option<Document>> {
    with_workspace(&state, |workspace| {
        workspace.move_document_if_elsewhere(id, parent.as_ref())
    })
}

/// Sends the document `id` to the system trash (spec 01).
#[tauri::command]
pub fn trash_document(state: State<'_, AppState>, id: Uuid) -> CommandResult<()> {
    with_workspace(&state, |workspace| workspace.trash_document(id))
}
