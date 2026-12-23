//! The inbox and the import (spec 09): listing with a live watcher, moving
//! files into the workspace and previewing them before they are imported.

use std::path::{Path, PathBuf};

use folio_core::Error;
use folio_core::display::{DisplayText, MarkdownContent};
use folio_core::documents::Document;
use folio_core::inbox::{
    self, ImportReport, InboxDocument, default_inbox_dir, inbox_is_hidden, watch_inbox,
};
use folio_core::paths::{RelativePath, tilde_path};
use folio_core::workspace::DirEntry;
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, Manager, State};

use super::{CommandResult, bridged, with_workspace};
use crate::memory;
use crate::state::{AppState, INBOX_EVENT};

/// The inbox folder: the user's choice, or the default (spec 09).
pub(super) fn inbox_dir(app: &AppHandle, state: &AppState) -> folio_core::Result<PathBuf> {
    let downloads = app.path().download_dir().ok();
    let default = default_inbox_dir(downloads.as_deref(), &state.services.home);
    state.services.global.inbox_location(&default)
}

/// Stops watching the inbox, if it was being watched.
fn drop_watcher(state: &AppState) {
    replace_watcher(state, None);
}

/// Watches `dir` and emits the whole new listing on each change. Live update
/// is best effort: a failure only goes to the log.
fn start_watcher(app: &AppHandle, state: &AppState, dir: PathBuf, listing: &[InboxDocument]) {
    let emitter = app.clone();
    let on_change = move |docs: Vec<InboxDocument>| {
        if let Err(error) = emitter.emit(INBOX_EVENT, docs) {
            log::warn!("cannot emit an inbox event: {error}");
        }
    };
    match watch_inbox(&dir, listing.to_vec(), on_change) {
        Ok(watcher) => replace_watcher(state, Some(watcher)),
        Err(error) => log::warn!("cannot watch the inbox: {error}"),
    }
}

fn replace_watcher(state: &AppState, watcher: Option<inbox::InboxWatcher>) {
    if let Ok(mut current) = state.inbox_watcher.lock() {
        *current = watcher;
    }
}

/// The inbox folder as the header shows it, with `~` for the home.
#[tauri::command]
pub fn get_inbox_dir(app: AppHandle, state: State<'_, AppState>) -> CommandResult<String> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    Ok(tilde_path(&dir, &state.services.home))
}

/// Whether the inbox lives inside the open workspace, so it is hidden from
/// the tree. `false` with no workspace open.
#[tauri::command]
pub fn is_inbox_hidden(app: AppHandle, state: State<'_, AppState>) -> CommandResult<bool> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    let Some(workspace) = state.workspace() else {
        return Ok(false);
    };
    Ok(inbox_is_hidden(&dir, workspace.root()))
}

/// Chooses the inbox folder; the UI lists again afterwards. Only the default
/// folder, the one just picked in `pick_inbox_dir` or the stored one is
/// accepted (`PathNotChosen` otherwise).
#[tauri::command]
pub fn set_inbox_dir(
    app: AppHandle,
    state: State<'_, AppState>,
    dir: PathBuf,
) -> CommandResult<()> {
    let downloads = app.path().download_dir().ok();
    let default = default_inbox_dir(downloads.as_deref(), &state.services.home);
    drop_watcher(&state);
    state
        .inbox_pick
        .set_location(&dir, &default, &state.services.global)
        .map_err(bridged)
}

/// The system folder picker for "Trocar pasta", which grants the folder it
/// returns to `set_inbox_dir`. `null` when the user cancels, and always on
/// Android, which has no picker.
#[cfg(desktop)]
#[tauri::command]
pub async fn pick_inbox_dir(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<Option<String>> {
    use tauri_plugin_dialog::DialogExt;
    let Some(picked) = app.dialog().file().blocking_pick_folder() else {
        return Ok(None);
    };
    let Ok(path) = picked.into_path() else {
        return Ok(None);
    };
    state.inbox_pick.choose(path.clone());
    Ok(Some(path.display().to_string()))
}

#[cfg(not(desktop))]
#[tauri::command]
pub async fn pick_inbox_dir() -> CommandResult<Option<String>> {
    Ok(None)
}

/// Lists the inbox and starts watching it; changes arrive as `inbox` events.
#[tauri::command]
pub fn list_inbox(app: AppHandle, state: State<'_, AppState>) -> CommandResult<Vec<InboxDocument>> {
    let listed = inbox_dir(&app, &state).and_then(|dir| Ok((inbox::list_inbox(&dir)?, dir)));
    let (listing, dir) = listed.map_err(|error| {
        drop_watcher(&state);
        bridged(error)
    })?;
    start_watcher(&app, &state, dir, &listing);
    Ok(listing)
}

/// Moves an inbox file into the workspace folder `dest`.
#[tauri::command(async)]
pub fn move_from_inbox(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: Vec<u8>,
    dest: RelativePath,
) -> CommandResult<Document> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    with_workspace(&state, |workspace| {
        workspace.move_from_inbox(&dir, &file_name, &dest)
    })
}

/// Imports files from anywhere into the workspace folder `dest`.
#[tauri::command(async)]
pub fn import_documents(
    app: AppHandle,
    state: State<'_, AppState>,
    sources: Vec<PathBuf>,
    dest: RelativePath,
) -> CommandResult<ImportReport> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    let staged = crate::staging::stage(&app, sources)
        .map_err(|error| bridged(Error::io(Path::new("import"), error)))?;
    let mut report = with_workspace(&state, |workspace| {
        workspace.import_documents(&staged.sources, &dest, &dir)
    })?;
    report.unreadable += staged.unreadable;
    Ok(report)
}

/// Receives into the root of the workspace a file another app asked the
/// Folio to open (spec 09, "Abrir com o Folio (Android)"): a `content://` URI
/// is copied out first, as in the import.
#[tauri::command(async)]
pub fn receive_opened(
    app: AppHandle,
    state: State<'_, AppState>,
    uri: PathBuf,
) -> CommandResult<Document> {
    let staged = crate::staging::stage(&app, vec![uri.clone()])
        .map_err(|error| bridged(Error::io(&uri, error)))?;
    // Not copied out: the provider gave no readable file (no permission, a
    // cloud file); the format is not the problem.
    let source = staged
        .sources
        .first()
        .ok_or_else(|| bridged(Error::Unreadable))?;
    with_workspace(&state, |workspace| workspace.receive_document(source))
}

/// Sends a file of the inbox to the Folio trash (spec 11).
#[tauri::command]
pub fn trash_from_inbox(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: Vec<u8>,
) -> CommandResult<()> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    with_workspace(&state, |workspace| {
        workspace.trash_inbox_file(&dir, &file_name)
    })
}

/// Every project and folder, for the destination dropdown.
#[tauri::command]
pub fn get_destinations(state: State<'_, AppState>) -> CommandResult<Vec<DirEntry>> {
    with_workspace(&state, |workspace| workspace.destinations())
}

/// The folder of the last import, to offer it again.
#[tauri::command]
pub fn get_last_destination(state: State<'_, AppState>) -> CommandResult<Option<RelativePath>> {
    with_workspace(&state, |workspace| workspace.last_destination())
}

/// The text of a TXT file of the inbox, for the preview.
#[tauri::command]
pub fn get_inbox_text_content(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: Vec<u8>,
) -> CommandResult<DisplayText> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    inbox::inbox_text_content(&dir, &file_name).map_err(bridged)
}

/// The HTML of a Markdown file of the inbox, for the preview.
#[tauri::command]
pub fn get_inbox_markdown_content(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: Vec<u8>,
) -> CommandResult<MarkdownContent> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    inbox::inbox_markdown_content(&dir, &file_name).map_err(bridged)
}

/// The bytes of a PDF or DOCX of the inbox, as raw binary like
/// `get_document_bytes`.
#[tauri::command(async)]
pub fn get_inbox_document_bytes(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: Vec<u8>,
    password: Option<String>,
) -> CommandResult<Response> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    let bytes = inbox::inbox_document_bytes(&dir, &file_name, password.as_deref());
    memory::release_free_memory();
    bytes.map(Response::new).map_err(bridged)
}

/// Opens the file manager with the inbox file `file_name` selected (spec 10).
#[tauri::command]
pub fn show_inbox_file_in_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: Vec<u8>,
) -> CommandResult<()> {
    let dir = inbox_dir(&app, &state).map_err(bridged)?;
    let file = inbox::inbox_file(&dir, &file_name).map_err(bridged)?;
    super::sharing::reveal(&app, &file)
}
