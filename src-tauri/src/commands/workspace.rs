//! Choosing and opening the workspace (spec 03), then indexing it in the
//! background (spec 05).

use std::path::PathBuf;
use std::sync::{Arc, Once, Weak};
use std::thread;
use std::time::Duration;

use folio_core::indexing::ScanOptions;
use folio_core::workspace::{Opened, Workspace, default_workspace_dir};
use tauri::{AppHandle, Emitter, Manager, State};

use super::{CommandResult, bridged};
use crate::state::AppState;

/// Emitted after each directory of the scan, with a `ScanProgress`.
const SCAN_PROGRESS: &str = "scan-progress";
/// Emitted when the scan and the hash pass are over; the UI reloads.
const SCAN_FINISHED: &str = "scan-finished";
/// Emitted while the metadata the library lacks is read; it asks again.
const LIBRARY_CHANGED: &str = "library-changed";

/// The directory the first-run dialog suggests: `Folio/` in the system's
/// documents directory. It is also the one path `open_workspace` and
/// `create_workspace` accept without a pick (spec 03).
/// On Android it is `Documents/Folio`, public with "All files access" and
/// private without (spec 03, "Workspace no Android"), so the Rust asks the
/// system: these commands are async, off the main thread the answer needs.
async fn default_dir(app: &AppHandle, state: &AppState) -> PathBuf {
    let documents = app.path().document_dir().ok();
    #[cfg(target_os = "android")]
    if let Some(private) = documents.as_deref() {
        let public = crate::storage::current(app).await.documents;
        return folio_core::workspace::android_workspace_dir(public.as_deref(), private);
    }
    default_workspace_dir(documents.as_deref(), &state.services.home)
}

#[tauri::command]
pub async fn get_default_workspace_dir(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<String> {
    Ok(default_dir(&app, &state).await.display().to_string())
}

/// Opens the system folder picker, in Rust, and remembers the choice: only
/// a folder picked here (or the default, or a registered workspace) may be
/// opened as a workspace. The path goes back only for the UI to show.
/// `null` when the user cancels, and always on Android, which has no picker.
#[cfg(desktop)]
#[tauri::command]
pub async fn pick_workspace_dir(
    app: AppHandle,
    state: State<'_, AppState>,
    default_path: String,
) -> CommandResult<Option<String>> {
    use tauri_plugin_dialog::DialogExt;
    let picker = app.dialog().file().set_directory(default_path);
    let Some(picked) = picker.blocking_pick_folder() else {
        return Ok(None);
    };
    let Ok(path) = picked.into_path() else {
        return Ok(None);
    };
    state.slot.choose(path.clone());
    Ok(Some(path.display().to_string()))
}

#[cfg(not(desktop))]
#[tauri::command]
pub async fn pick_workspace_dir(_default_path: String) -> CommandResult<Option<String>> {
    Ok(None)
}

/// Opens the last workspace. `false` on the first run, when the UI shows the
/// dialog to choose one.
#[tauri::command]
pub async fn open_last_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<bool> {
    let opened = open_on_start(&app, &state).await.map_err(bridged)?;
    let Some(opened) = opened else {
        return Ok(false);
    };
    start(&app, opened);
    Ok(true)
}

/// Desktop opens the last workspace; Android always the default dir, so a
/// revoked access lands in the private folder (spec 03, "Workspace no
/// Android").
#[cfg(not(target_os = "android"))]
async fn open_on_start(_app: &AppHandle, state: &AppState) -> folio_core::Result<Option<Opened>> {
    state.slot.open_last(&state.services)
}

#[cfg(target_os = "android")]
async fn open_on_start(app: &AppHandle, state: &AppState) -> folio_core::Result<Option<Opened>> {
    let default = default_dir(app, state).await;
    state.slot.open_default(&default, &state.services)
}

/// Opens the workspace at `path`, which must exist and be one the user
/// chose (`PathNotChosen` otherwise).
#[tauri::command]
pub async fn open_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    path: PathBuf,
) -> CommandResult<()> {
    let default = default_dir(&app, &state).await;
    let opened = state
        .slot
        .open_chosen(&path, &default, &state.services)
        .map_err(bridged)?;
    start(&app, opened);
    Ok(())
}

/// Opens the workspace at `path`, creating the directory if needed: the
/// confirmation of the first-run dialog. Only a path the user chose. `default_project` is the name, in
/// the active language, of the project a new empty workspace starts with.
#[tauri::command]
pub async fn create_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    path: PathBuf,
    default_project: String,
) -> CommandResult<()> {
    let default = default_dir(&app, &state).await;
    let opened = state
        .slot
        .create_chosen(&path, &default, &default_project, &state.services)
        .map_err(bridged)?;
    start(&app, opened);
    Ok(())
}

/// Indexes a workspace just opened on its own thread. A reused one is
/// already indexed (a reload of the webview, StrictMode in dev).
fn start(app: &AppHandle, opened: Opened) {
    if !opened.fresh {
        return;
    }
    purge_trash_daily(app);
    let workspace = opened.workspace;
    let app = app.clone();
    thread::spawn(move || index(&app, &workspace));
}

/// Once a day, while the app stays open, deletes the trash items past their
/// 30 days (spec 11); opening the workspace does it too. One thread for the
/// whole run: each round looks up the workspace open at that moment.
fn purge_trash_daily(app: &AppHandle) {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let app = app.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(24 * 60 * 60));
                purge_open_workspace(&app);
            }
        });
    });
}

fn purge_open_workspace(app: &AppHandle) {
    let Some(workspace) = app.state::<AppState>().workspace() else {
        return;
    };
    if let Err(error) = workspace.purge_expired_trash() {
        log::warn!("cannot purge the folio trash: {error}");
    }
}

/// The scan on opening, then the hash pass (spec 05), then the metadata the
/// library still lacks (spec 17). Failures are logged: the next scan catches up.
fn index(app: &AppHandle, workspace: &Arc<Workspace>) {
    let options = ScanOptions {
        remove_temp_files: true,
    };
    let mut report = |progress| _ = app.emit(SCAN_PROGRESS, progress);
    if let Err(error) = workspace.full_scan(options, &mut report) {
        log::warn!("scan failed: {error}");
    }
    if let Err(error) = workspace.hash_stale_documents() {
        log::warn!("hash pass failed: {error}");
    }
    _ = app.emit(SCAN_FINISHED, ());
    read_library_metadata(app, workspace);
}

/// Reads the metadata the library lacks now, and again each time the core says
/// a pass is due, on a thread per pass. Closing the app ends it; each row is
/// written by one statement, so none is left half.
fn read_library_metadata(app: &AppHandle, workspace: &Arc<Workspace>) {
    let app = app.clone();
    // Weak: the workspace keeps this closure and must still be dropped.
    let weak = Arc::downgrade(workspace);
    workspace.on_metadata_due(move || {
        let (app, weak) = (app.clone(), weak.clone());
        let run = move || run_metadata_passes(&app, &weak);
        thread::Builder::new().spawn(run).map(drop)
    });
}

fn run_metadata_passes(app: &AppHandle, workspace: &Weak<Workspace>) {
    let Some(workspace) = workspace.upgrade() else {
        return;
    };
    workspace.run_metadata_passes(&|| _ = app.emit(LIBRARY_CHANGED, ()));
    crate::memory::release_free_memory();
}
