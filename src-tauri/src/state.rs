//! What the app builds once at startup and shares with every command.

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use folio_core::clock::SystemClock;
use folio_core::conversion::{ConversionEvent, ConversionQueue};
use folio_core::db::GlobalDb;
use folio_core::ids::UuidV7Ids;
use folio_core::inbox::{InboxPick, InboxWatcher};
use folio_core::integrity::SystemTrash;
use folio_core::services::Services;
use folio_core::workspace::{FolioDirStore, Workspace, WorkspaceSlot};
use tauri::{AppHandle, Emitter, Manager};

use crate::memory;

/// The app's shared state, managed by Tauri.
pub struct AppState {
    pub services: Services,
    /// The open workspace: one per window, and 0.1.0 has one window.
    pub slot: WorkspaceSlot,
    /// The inbox folder the user picked last (spec 09).
    pub inbox_pick: InboxPick,
    /// Conversions, one at a time in the background (spec 08).
    pub conversions: ConversionQueue,
    /// Watches the inbox folder while the inbox is listed (spec 09).
    pub inbox_watcher: Mutex<Option<InboxWatcher>>,
    /// Created on the first "Copiar arquivo" and kept while the app runs:
    /// on Wayland, the app that copied serves the clipboard (spec 10).
    #[cfg(desktop)]
    pub clipboard: Mutex<Option<arboard::Clipboard>>,
}

/// The event that carries each [`folio_core::conversion::ConversionEvent`].
pub const CONVERSION_EVENT: &str = "conversion";

/// The event that carries the inbox listing each time it changes.
pub const INBOX_EVENT: &str = "inbox";

impl AppState {
    /// The open workspace, if any.
    pub fn workspace(&self) -> Option<Arc<Workspace>> {
        self.slot.current()
    }
}

/// Opens the global database in `<data dir>/folio/` (spec 02) and builds the
/// production services around it.
pub fn build(app: &AppHandle) -> Result<AppState, Box<dyn std::error::Error>> {
    let paths = app.path();
    let data_dir = paths.data_dir()?.join("folio");
    fs::create_dir_all(&data_dir)?;
    let services = services(&paths.home_dir()?, &data_dir)?;
    Ok(AppState {
        services,
        slot: WorkspaceSlot::default(),
        inbox_pick: InboxPick::default(),
        conversions: ConversionQueue::new(conversion_emitter(app.clone())),
        inbox_watcher: Mutex::default(),
        #[cfg(desktop)]
        clipboard: Mutex::default(),
    })
}

/// Forwards each conversion event to the UI. A job that ended has freed its
/// document model and bytes: that memory goes back to the system.
fn conversion_emitter(app: AppHandle) -> impl Fn(ConversionEvent) + Send + Sync + 'static {
    move |event| {
        let ended = matches!(
            event,
            ConversionEvent::Finished { .. }
                | ConversionEvent::Failed { .. }
                | ConversionEvent::Cancelled { .. }
        );
        if let Err(error) = app.emit(CONVERSION_EVENT, event) {
            log::warn!("cannot emit a conversion event: {error}");
        }
        if ended {
            memory::release_free_memory();
        }
    }
}

fn services(home: &Path, data_dir: &Path) -> folio_core::Result<Services> {
    let clock = Arc::new(SystemClock);
    let ids = Arc::new(UuidV7Ids);
    let global = GlobalDb::open(&data_dir.join("folio.db"), clock.clone(), ids.clone())?;
    Ok(Services {
        home: home.to_path_buf(),
        global,
        store: Box::new(FolioDirStore),
        clock,
        ids,
        trash: Arc::new(SystemTrash),
    })
}
