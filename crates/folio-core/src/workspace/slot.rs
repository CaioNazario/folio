//! The workspace open in this process (spec 03, "Ao iniciar o app"). Opening
//! the one already open reuses it, and so does returning to one still held
//! after a switch: their locks belong to this process, so it takes back
//! what it holds instead of locking it again. `WorkspaceInUse` means another
//! process, except for the instant in which the last holder here is still
//! closing a replaced workspace.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, RwLock, Weak};

use super::store::refuse_linked_state;
use super::validate::{FOLIO_DIR, validate_root};
use super::{Workspace, validate_name};
use crate::indexing::ScanOptions;
use crate::paths::Location;
use crate::services::Services;
use crate::{Error, Result};

/// Holds the open workspace, one per window.
#[derive(Default)]
pub struct WorkspaceSlot {
    current: RwLock<Option<Arc<Workspace>>>,
    /// The replaced workspaces. A scan, a pass or a conversion may still hold
    /// one, and with it the lock of its folder.
    replaced: Mutex<Vec<Weak<Workspace>>>,
    /// Directories the user picked, or the core offered, to open as a
    /// workspace (spec 03, "Primeira execução").
    pub(super) chosen: Mutex<Vec<PathBuf>>,
}

/// The result of opening through the slot.
pub struct Opened {
    pub workspace: Arc<Workspace>,
    /// `false` when it was already the current one: nothing to index.
    pub fresh: bool,
    /// How to scan it, when `fresh`.
    pub scan: ScanOptions,
}

impl Opened {
    fn anew(workspace: Arc<Workspace>) -> Self {
        let scan = ScanOptions {
            remove_temp_files: true,
        };
        Self {
            workspace,
            fresh: true,
            scan,
        }
    }

    /// Its temporary files may belong to what kept it open, such as a
    /// conversion still writing.
    fn returned(workspace: Arc<Workspace>) -> Self {
        let mut opened = Self::anew(workspace);
        opened.scan.remove_temp_files = false;
        opened
    }

    /// The one already current: nothing to scan.
    fn current(workspace: Arc<Workspace>) -> Self {
        let mut opened = Self::returned(workspace);
        opened.fresh = false;
        opened
    }
}

impl WorkspaceSlot {
    /// The open workspace, if any.
    pub fn current(&self) -> Option<Arc<Workspace>> {
        let current = self.current.read().unwrap_or_else(PoisonError::into_inner);
        current.clone()
    }

    /// Opens the last workspace, or reuses it when it is the one already
    /// open; `None` on the first run.
    pub fn open_last(&self, services: &Services) -> Result<Option<Opened>> {
        let Some(root) = Workspace::last_root(services)? else {
            return Ok(None);
        };
        self.open(&root, services).map(Some)
    }

    /// Android (spec 03, "Workspace no Android"): opens `default` when it is
    /// already a workspace; `None` when the UI should offer to create it.
    pub fn open_default(&self, default: &Path, services: &Services) -> Result<Option<Opened>> {
        if !default.join(FOLIO_DIR).is_dir() {
            return Ok(None);
        }
        self.open(default, services).map(Some)
    }

    /// Creates the directory `root` when needed and opens it: the
    /// confirmation of the first-run dialog. A root without projects gets
    /// `default_project`, named by the UI in its language (spec 03).
    pub fn create(
        &self,
        root: &Path,
        services: &Services,
        default_project: &str,
    ) -> Result<Opened> {
        let name = validate_name(default_project)?;
        fs::create_dir_all(root).map_err(|e| Error::io(root, e))?;
        let opened = self.open(root, services)?;
        let added = add_default_project(&opened.workspace, &name);
        if added.is_err() {
            self.close_unindexed(&opened);
        }
        added.map(|()| opened)
    }

    /// Opens `root`, or reuses it when this process still holds it.
    pub fn open(&self, root: &Path, services: &Services) -> Result<Opened> {
        // Held while opening: two calls at once (StrictMode, a reload) must
        // not both try to take the lock.
        let mut current = self.current.write().unwrap_or_else(PoisonError::into_inner);
        let same = |open: &&Arc<Workspace>| open.root() == root && open.keeps_its_database();
        if let Some(open) = current.as_ref().filter(same) {
            return Ok(Opened::current(open.clone()));
        }
        // Switching closes the open one (database and lock) before opening
        // the other (spec 03, "Trocar de workspace").
        if let Some(replaced) = current.take() {
            self.set_aside(replaced);
        }
        let opened = match self.still_held(root) {
            Some(held) => Opened::returned(return_to(held, services)?),
            None => Opened::anew(Arc::new(Workspace::open(root, services)?)),
        };
        *current = Some(opened.workspace.clone());
        Ok(opened)
    }

    /// Takes out a workspace just opened that the app will not get, so that
    /// the next try opens it again and scans it.
    fn close_unindexed(&self, opened: &Opened) {
        let mut current = self.current.write().unwrap_or_else(PoisonError::into_inner);
        let unindexed =
            |open: &mut Arc<Workspace>| opened.fresh && Arc::ptr_eq(open, &opened.workspace);
        if let Some(workspace) = current.take_if(unindexed) {
            self.set_aside(workspace);
        }
    }

    fn set_aside(&self, workspace: Arc<Workspace>) {
        workspace.passes.stop();
        let mut replaced = self.replaced.lock().unwrap_or_else(PoisonError::into_inner);
        // Forgets the ones already closed, and an older entry of this root.
        replaced.retain(|other| {
            let other = other.upgrade();
            other.is_some_and(|other| other.root() != workspace.root())
        });
        replaced.push(Arc::downgrade(&workspace));
    }

    /// The replaced workspace of `root` that is still open. One whose folder
    /// was recreated on disk does not count: its database is gone.
    fn still_held(&self, root: &Path) -> Option<Arc<Workspace>> {
        let replaced = self.replaced.lock().unwrap_or_else(PoisonError::into_inner);
        let mut open = replaced.iter().filter_map(Weak::upgrade);
        open.find(|workspace| workspace.root() == root && workspace.keeps_its_database())
    }
}

/// Takes a replaced workspace back as the one just opened.
fn return_to(workspace: Arc<Workspace>, services: &Services) -> Result<Arc<Workspace>> {
    validate_root(workspace.root(), &services.home)?;
    refuse_linked_state(workspace.root())?;
    let location = Location::Path(workspace.root().to_path_buf());
    services.global.remember_workspace(&location)?;
    workspace.passes.resume();
    Ok(workspace)
}

/// Creates the project `name` when the root has none. A file already
/// called `name` is left alone: the workspace just opens without it.
fn add_default_project(workspace: &Workspace, name: &str) -> Result<()> {
    if !workspace.list_dirs(None)?.is_empty() {
        return Ok(());
    }
    match workspace.create_project(name) {
        Err(Error::AlreadyExists(_)) => Ok(()),
        created => created.map(drop),
    }
}

#[cfg(test)]
mod tests;
