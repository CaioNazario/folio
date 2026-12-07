//! "All files access" and the move to the public Documents/Folio (spec 03,
//! "Workspace no Android").

use std::io;
use std::path::Path;

use folio_core::Error;
use folio_core::workspace::{
    AppStorageStore, MigrationOutcome, StorageAccess, android_workspace_dir, migrate_to_public,
};
use tauri::{AppHandle, Manager, State};

use super::{CommandResult, bridged};
use crate::state::AppState;
use crate::storage;

#[tauri::command]
pub async fn get_storage_access(app: AppHandle) -> StorageAccess {
    storage::current(&app).await.access
}

#[tauri::command]
pub async fn request_storage_access(app: AppHandle) -> StorageAccess {
    storage::request(&app).await.access
}

/// Moves the private workspace to `Documents/Folio`; only with the access,
/// which the Rust asks the system for, never the page.
#[tauri::command]
pub async fn migrate_to_public_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CommandResult<MigrationOutcome> {
    let documents = storage::current(&app).await.documents;
    let documents = documents
        .ok_or(Error::StorageAccessDenied)
        .map_err(bridged)?;
    let private_documents = app.path().document_dir().map_err(|error| {
        log::warn!("no private documents dir: {error}");
        bridged(Error::io(Path::new("Documents"), io::ErrorKind::NotFound))
    })?;
    let private = android_workspace_dir(None, &private_documents);
    let public = android_workspace_dir(Some(&documents), &private_documents);
    let store = AppStorageStore::new(&state.data_dir);
    migrate_to_public(&private, &public, &store, &state.services.global).map_err(bridged)
}
