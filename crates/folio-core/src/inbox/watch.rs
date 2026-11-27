//! The live update of the inbox: a watcher on its folder only, without
//! recursion, while the app is open (spec 09, "Atualização ao vivo").

use std::path::{Path, PathBuf};
use std::time::Duration;

use notify_debouncer_full::notify::{self, RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{DebounceEventResult, Debouncer, RecommendedCache, new_debouncer};

use super::{InboxDocument, ListingTracker, list_inbox};
use crate::{Error, Result};

/// How long the folder must stay quiet before it is relisted.
const DEBOUNCE: Duration = Duration::from_millis(500);

/// Watches the inbox folder until dropped.
pub struct InboxWatcher {
    _debouncer: Debouncer<RecommendedWatcher, RecommendedCache>,
}

/// Watches the inbox folder `dir`. After each batch of events (500 ms of
/// debounce) it relists the folder and calls `on_change` with the new
/// listing, only when it differs from the last one; `initial` is the
/// listing the UI already has.
pub fn watch_inbox(
    dir: &Path,
    initial: Vec<InboxDocument>,
    on_change: impl FnMut(Vec<InboxDocument>) + Send + 'static,
) -> Result<InboxWatcher> {
    let relist = relister(dir.to_path_buf(), ListingTracker::new(initial), on_change);
    let mut debouncer = new_debouncer(DEBOUNCE, None, relist).map_err(|e| watch_error(dir, e))?;
    debouncer
        .watch(dir, RecursiveMode::NonRecursive)
        .map_err(|e| watch_error(dir, e))?;
    Ok(InboxWatcher {
        _debouncer: debouncer,
    })
}

/// What runs after each batch: relisting a directory is cheap, and spares
/// reading the events one by one.
fn relister(
    dir: PathBuf,
    mut tracker: ListingTracker,
    mut on_change: impl FnMut(Vec<InboxDocument>) + Send + 'static,
) -> impl FnMut(DebounceEventResult) + Send + 'static {
    move |_events| match list_inbox(&dir) {
        Ok(listing) if tracker.update(listing.clone()) => on_change(listing),
        Ok(_) => {}
        Err(error) => log::warn!("cannot relist the inbox: {error}"),
    }
}

fn watch_error(dir: &Path, error: notify::Error) -> Error {
    Error::io(dir, std::io::Error::other(error))
}
