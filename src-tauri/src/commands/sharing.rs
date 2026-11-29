//! Handing documents to the system (spec 10). The frontend sends an id; the
//! core resolves the path, which never crosses the bridge.

use std::path::Path;

use folio_core::Error;
use folio_core::paths::RelativePath;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use super::{CommandResult, bridged, with_workspace};
use crate::state::AppState;

/// Opens the file manager with the document `id` selected; without the
/// `FileManager1` interface, the plugin opens its folder.
#[tauri::command]
pub fn show_document_in_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Uuid,
) -> CommandResult<()> {
    let file = with_workspace(&state, |workspace| workspace.document_file(id))?;
    reveal(&app, &file)
}

/// Opens the project or folder at `path` in the file manager (spec 10).
#[tauri::command]
pub fn show_dir_in_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    path: RelativePath,
) -> CommandResult<()> {
    let dir = with_workspace(&state, |workspace| workspace.dir_file(&path))?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| bridged(Error::io(&dir, std::io::Error::other(e.to_string()))))
}

/// Shows `file` in the file manager.
pub fn reveal(app: &AppHandle, file: &Path) -> CommandResult<()> {
    app.opener()
        .reveal_item_in_dir(file)
        .map_err(|e| bridged(Error::io(file, std::io::Error::other(e.to_string()))))
}
