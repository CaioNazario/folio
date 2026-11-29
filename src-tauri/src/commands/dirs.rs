//! Operations on projects and folders (spec 03, "Operações em projetos e
//! pastas").

use folio_core::paths::RelativePath;
use tauri::State;

use super::{CommandResult, with_workspace};
use crate::state::AppState;

/// Renames the project or folder at `path` to `new_name`, in place, and
/// returns its new path.
#[tauri::command]
pub fn rename_dir(
    state: State<'_, AppState>,
    path: RelativePath,
    new_name: String,
) -> CommandResult<RelativePath> {
    with_workspace(&state, |workspace| workspace.rename_dir(&path, &new_name))
}

/// Sends the project or folder at `path`, with everything inside, to the
/// system trash (spec 01).
#[tauri::command]
pub fn trash_dir(state: State<'_, AppState>, path: RelativePath) -> CommandResult<()> {
    with_workspace(&state, |workspace| workspace.delete_dir(&path))
}

/// Gives the project or folder at `path` the icon `icon`, a Lucide name from
/// the frontend's list; `null` goes back to the default folder.
#[tauri::command]
pub fn set_dir_icon(
    state: State<'_, AppState>,
    path: RelativePath,
    icon: Option<String>,
) -> CommandResult<()> {
    with_workspace(&state, |workspace| {
        workspace.set_icon(&path, icon.as_deref())
    })
}

/// Creates the project `name` at the workspace root and returns its path.
#[tauri::command]
pub fn create_project(state: State<'_, AppState>, name: String) -> CommandResult<RelativePath> {
    with_workspace(&state, |workspace| workspace.create_project(&name))
}
