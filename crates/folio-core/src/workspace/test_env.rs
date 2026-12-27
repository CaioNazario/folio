//! A home directory, global database and fakes for workspace tests.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use crate::db::GlobalDb;
use crate::services::Services;
use crate::testing::{ManualClock, SequentialIds};
use crate::workspace::{AppStorageStore, FolioDirStore, Workspace, WorkspaceStore};

/// Where `with_app_storage` keeps the app's data, inside the home.
const APP_DATA: &str = ".app-data";

pub struct TestEnv {
    home: tempfile::TempDir,
    pub services: Services,
    pub clock: Arc<ManualClock>,
}

impl TestEnv {
    /// A fresh home with the global database in it; the clock starts at 1000.
    pub fn new() -> Self {
        Self::with_store(|_| Box::new(FolioDirStore))
    }

    /// Like `new`, with the workspace state in app storage (Android), kept in
    /// `<home>/.app-data`.
    pub fn with_app_storage() -> Self {
        Self::with_store(|home| {
            fs::create_dir(home.join(APP_DATA)).unwrap();
            Box::new(AppStorageStore::new(&home.join(APP_DATA)))
        })
    }

    /// The store of `with_app_storage`, for code that needs it by type.
    pub fn app_storage(&self) -> AppStorageStore {
        AppStorageStore::new(&self.home().join(APP_DATA))
    }

    fn with_store(store: impl FnOnce(&Path) -> Box<dyn WorkspaceStore>) -> Self {
        let home = tempfile::tempdir().unwrap();
        let clock = Arc::new(ManualClock::at(1_000));
        let ids = Arc::new(SequentialIds::default());
        let global_path = home.path().join(".global.db");
        let global = GlobalDb::open(&global_path, clock.clone(), ids.clone()).unwrap();
        let services = Services {
            home: home.path().to_path_buf(),
            global,
            store: store(home.path()),
            clock: clock.clone(),
            ids,
        };
        Self {
            home,
            services,
            clock,
        }
    }

    pub fn home(&self) -> &Path {
        self.home.path()
    }

    /// Creates `<home>/<name>` and returns its path.
    pub fn dir(&self, name: &str) -> PathBuf {
        let dir = self.home().join(name);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Opens `<home>/Folio` as a workspace, creating the directory.
    pub fn open_workspace(&self) -> Workspace {
        Workspace::open(&self.dir("Folio"), &self.services).unwrap()
    }
}

/// How long an action that has to wait is watched not to finish.
pub const STILL_WAITING: Duration = Duration::from_millis(200);

/// How long an action that has to finish may take before the test fails.
pub const FINISHES_WITHIN: Duration = Duration::from_secs(10);

/// Runs `action` on a thread of its own, which is never joined: one that
/// hangs fails the test by time instead of hanging the suite.
pub fn on_another_thread<T: Send + 'static>(
    workspace: &Arc<Workspace>,
    action: impl FnOnce(&Workspace) -> T + Send + 'static,
) -> Receiver<T> {
    let (done, result) = channel();
    let workspace = workspace.clone();
    thread::spawn(move || done.send(action(&workspace)));
    result
}
