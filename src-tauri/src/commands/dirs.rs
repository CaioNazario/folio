//! Operations on projects and folders (spec 03, "Operações em projetos e
//! pastas").

use folio_core::paths::RelativePath;
use tauri::State;

use super::{CommandResult, with_workspace};
use crate::state::AppState;

/// Creates the project `name` at the workspace root and returns its path.
#[tauri::command]
pub fn create_project(state: State<'_, AppState>, name: String) -> CommandResult<RelativePath> {
    with_workspace(&state, |workspace| workspace.create_project(&name))
}
