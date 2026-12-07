//! "All files access" on Android (spec 03, "Workspace no Android"): the
//! Kotlin `FolioPlugin` asks the system. Desktop has no such permission.

use std::path::PathBuf;

use folio_core::workspace::StorageAccess;
use serde::Deserialize;
use tauri::AppHandle;

/// What the system says: the state and, only when granted, the public
/// Documents folder.
#[derive(Deserialize)]
pub struct StorageState {
    pub access: StorageAccess,
    pub documents: Option<PathBuf>,
}

impl StorageState {
    /// Desktop, and an Android that could not be asked: stay private.
    fn without(access: StorageAccess) -> Self {
        Self {
            access,
            documents: None,
        }
    }
}

/// The state right now.
pub async fn current(app: &AppHandle) -> StorageState {
    ask(app, "storageAccess").await
}

/// Opens the system screen and answers with the state once the user is back.
pub async fn request(app: &AppHandle) -> StorageState {
    ask(app, "requestStorageAccess").await
}

#[cfg(target_os = "android")]
async fn ask(app: &AppHandle, command: &str) -> StorageState {
    use tauri::Manager;
    let plugin = app.state::<android::FolioPlugin>();
    match plugin.0.run_mobile_plugin_async(command, ()).await {
        Ok(state) => state,
        Err(error) => {
            log::warn!("cannot ask for file access: {error}");
            StorageState::without(StorageAccess::Denied)
        }
    }
}

#[cfg(not(target_os = "android"))]
async fn ask(_app: &AppHandle, _command: &str) -> StorageState {
    StorageState::without(StorageAccess::Unsupported)
}

#[cfg(target_os = "android")]
pub mod android {
    use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
    use tauri::{Manager, Wry};

    /// The handle to `app.folio.document.FolioPlugin`, in the app module.
    pub struct FolioPlugin(pub PluginHandle<Wry>);

    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new("folio")
            .setup(|app, api| {
                let handle = api.register_android_plugin("app.folio.document", "FolioPlugin")?;
                app.manage(FolioPlugin(handle));
                Ok(())
            })
            .build()
    }
}
