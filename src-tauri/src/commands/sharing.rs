//! Handing documents to the system (spec 10). The frontend sends an id; the
//! core resolves the path, which never crosses the bridge.

use std::path::{Path, PathBuf};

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

/// Puts the document `id` on the clipboard as a file (`text/uri-list`), to
/// paste in the file manager or a messaging app (spec 10, "Copiar arquivo").
#[tauri::command]
pub fn copy_document_file(state: State<'_, AppState>, id: Uuid) -> CommandResult<()> {
    let file = with_workspace(&state, |workspace| workspace.document_file(id))?;
    copy_file(&state, file).map_err(bridged)
}

/// Sets `file` on the clipboard kept in the app state, creating it once.
fn copy_file(state: &AppState, file: PathBuf) -> folio_core::Result<()> {
    let unavailable = |e: arboard::Error| Error::ClipboardUnavailable(e.to_string());
    let mut kept = state
        .clipboard
        .lock()
        .map_err(|_| Error::ClipboardUnavailable("clipboard lock poisoned".into()))?;
    if kept.is_none() {
        *kept = Some(arboard::Clipboard::new().map_err(unavailable)?);
    }
    let clipboard = kept.as_mut().expect("created above");
    clipboard.set().file_list(&[file]).map_err(unavailable)
}

/// Shows `file` in the file manager.
pub fn reveal(app: &AppHandle, file: &Path) -> CommandResult<()> {
    app.opener()
        .reveal_item_in_dir(file)
        .map_err(|e| bridged(Error::io(file, std::io::Error::other(e.to_string()))))
}
