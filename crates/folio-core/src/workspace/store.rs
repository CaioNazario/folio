//! Where a workspace keeps its own state (spec 02, `WorkspaceStore`).

use std::path::Path;
use std::{fs, io};

use super::validate::FOLIO_DIR;
use crate::db::{OpenedDatabase, open_database};
use crate::integrity::{WorkspaceGuard, create_private_dir, ensure_private_file, tighten_dir};
use crate::{Error, Result};

/// Opens the state of a workspace: its lock, temp dir and database. Desktop
/// keeps it in `<workspace>/.folio/` (`FolioDirStore`); Android keeps the
/// database and lock in app storage (`AppStorageStore`).
pub trait WorkspaceStore: Send + Sync {
    /// Takes exclusive hold of the state of the workspace at `root`, empties
    /// its temp dir and opens its database with `migrations`.
    fn open(&self, root: &Path, migrations: &[&str]) -> Result<WorkspaceState>;
}

/// The open state of a workspace. Dropping it closes the database, then
/// releases the lock.
pub struct WorkspaceState {
    pub db: OpenedDatabase,
    pub guard: WorkspaceGuard,
}

/// What `.folio/` holds, none of which may be a symlink.
const STATE_FILES: [&str; 3] = ["tmp", "lock", "folio.db"];

/// State in `<workspace>/.folio/`: `folio.db`, `tmp/` and `lock`.
pub struct FolioDirStore;

impl WorkspaceStore for FolioDirStore {
    fn open(&self, root: &Path, migrations: &[&str]) -> Result<WorkspaceState> {
        let folio = root.join(FOLIO_DIR);
        create_dir_if_missing(&folio)?;
        STATE_FILES
            .iter()
            .try_for_each(|name| refuse_symlink(&folio.join(name)))?;
        // The lock comes before the database: another window's open is
        // refused before anything here is touched (spec 01, guarantee 7).
        let guard = WorkspaceGuard::acquire(&folio)?;
        let db_path = folio.join("folio.db");
        ensure_private_file(&db_path).map_err(|e| Error::io(&db_path, e))?;
        let db = open_database(&db_path, migrations)?;
        Ok(WorkspaceState { db, guard })
    }
}

/// `.folio/` is Folio's own directory, so finding it already there is normal,
/// as long as it is a real directory: a symlink would send the state (and the
/// emptying of `tmp/`) to wherever it points.
pub(super) fn create_dir_if_missing(dir: &Path) -> Result<()> {
    match create_private_dir(dir) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(Error::io(dir, e)),
        _ => {}
    }
    refuse_symlink(dir)?;
    // Older versions made it open to everyone; it is Folio's own, so close it.
    tighten_dir(dir).map_err(|e| Error::io(dir, e))
}

/// Refuses a link in any part of `<root>/.folio` a workspace reads or writes,
/// as each opening does, the return to a held one included.
pub(super) fn refuse_linked_state(root: &Path) -> Result<()> {
    let folio = root.join(FOLIO_DIR);
    refuse_symlink(&folio)?;
    let mut entries = STATE_FILES.iter().chain(&["trash"]);
    entries.try_for_each(|name| refuse_symlink(&folio.join(name)))
}

pub(crate) fn refuse_symlink(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(Error::UnsafeStateDir(path.to_path_buf())),
        _ => Ok(()),
    }
}
