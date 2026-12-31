//! Opening a workspace (spec 03, "Passos da abertura").

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rusqlite::Connection;
use uuid::Uuid;

use crate::clock::Clock;
use crate::epub::EpubSessions;
use crate::ids::IdGenerator;
use crate::indexing::fs_id::FsId;
use crate::integrity::WorkspaceGuard;
use crate::paths::{Location, RelativePath};
use crate::services::Services;
use crate::tables::TableSessions;
use crate::workspace::connection::{ConnectionGuard, ReadGuard, SharedConnection};
use crate::workspace::icons;
use crate::workspace::meta::{Meta, load_or_create_meta};
use crate::workspace::schema::MIGRATIONS;
use crate::workspace::store::{WorkspaceState, refuse_linked_state};
use crate::workspace::validate::{FOLIO_DIR, validate_root};
use crate::{Error, Result};

/// An open workspace. Dropping it closes the database and releases the lock,
/// so switching workspaces is dropping one and opening another.
pub struct Workspace {
    root: PathBuf,
    /// Whether the database came with a `.folio` in the root (on Android it
    /// stays in the app's storage).
    pub(crate) state_in_root: bool,
    meta: Meta,
    recovered: bool,
    db_path: PathBuf,
    /// The file at `db_path` when it was opened.
    db_identity: Option<FsId>,
    pub(crate) ids: Arc<dyn IdGenerator>,
    pub(crate) clock: Arc<dyn Clock>,
    // Declared before the guard: fields drop in order, so the database
    // closes before the lock is released.
    pub(crate) conn: SharedConnection,
    /// The tables being read (spec 12).
    pub(crate) tables: TableSessions,
    /// The books being read (spec 14).
    pub(crate) epubs: EpubSessions,
    /// The list of the library (spec 17).
    pub(crate) library: crate::library::LibraryCache,
    /// The reading of the metadata the library lacks (spec 17).
    pub(crate) passes: crate::library::Passes,
    /// `covers/`, next to the database, wherever the store keeps it.
    pub(crate) covers: PathBuf,
    guard: WorkspaceGuard,
}

/// Empties the write-ahead log of a database no longer at its path: SQLite
/// leaves it behind for a file that moved, and would replay it into the one
/// now there. Done on closing, after the last write of whoever held it.
impl Drop for Workspace {
    fn drop(&mut self) {
        if self.keeps_its_database() {
            return;
        }
        // Never waits: not even for a batch whose thread died holding it.
        let conn = self.conn.closing();
        let checkpoint = "PRAGMA wal_checkpoint(TRUNCATE)";
        if let Err(error) = conn.query_row(checkpoint, [], |_| Ok(())) {
            log::warn!("cannot empty the log of a replaced database: {error}");
        }
    }
}

fn identity_at(path: &Path) -> Option<FsId> {
    let found = fs::symlink_metadata(path).ok()?;
    Some(FsId::from_metadata(&found))
}

impl Workspace {
    /// Validates `root`, takes its lock, opens its database and records it in
    /// the global database.
    pub fn open(root: &Path, services: &Services) -> Result<Self> {
        validate_root(root, &services.home)?;
        let WorkspaceState { db, guard } = services.store.open(root, MIGRATIONS)?;
        // Opening empties old trash items: never through a planted link.
        refuse_linked_state(root)?;
        let meta = load_or_create_meta(&db.conn, &*services.clock, &*services.ids)
            .map_err(|e| Error::database(&db.path, e))?;
        services
            .global
            .remember_workspace(&Location::Path(root.to_path_buf()))?;
        let workspace = Self::assemble(root, meta, WorkspaceState { db, guard }, services);
        // Missing documents past 30 days leave the index on opening (spec 05).
        workspace.purge_expired_missing()?;
        workspace.tidy_trash();
        Ok(workspace)
    }

    /// Whether the database opened is still the file at its path: `false`
    /// once it was deleted or replaced, as with its folder. A link put there
    /// is another file.
    pub(crate) fn keeps_its_database(&self) -> bool {
        self.db_identity.is_some() && identity_at(&self.db_path) == self.db_identity
    }

    fn assemble(root: &Path, meta: Meta, state: WorkspaceState, services: &Services) -> Self {
        let WorkspaceState { db, guard } = state;
        Self {
            root: root.to_path_buf(),
            state_in_root: root.join(FOLIO_DIR).is_dir(),
            meta,
            recovered: db.recovered,
            db_identity: identity_at(&db.path),
            covers: db.path.with_file_name("covers"),
            db_path: db.path,
            ids: services.ids.clone(),
            clock: services.clock.clone(),
            conn: SharedConnection::new(db.conn),
            tables: TableSessions::default(),
            epubs: EpubSessions::default(),
            library: Default::default(),
            passes: Default::default(),
            guard,
        }
    }

    /// The workspace's own id, kept in its database (table `meta`).
    pub fn id(&self) -> Uuid {
        self.meta.id
    }

    /// When Folio first opened this directory, in ms since the Unix epoch.
    pub fn created_at(&self) -> i64 {
        self.meta.created_at
    }

    /// The database was unusable and was rebuilt: the user must be told that
    /// favorites, icons, recents and conversion links may be lost (spec 01).
    pub fn recovered(&self) -> bool {
        self.recovered
    }

    /// Sets the icon of the project or folder at `path`; `None` restores the
    /// default. The core does not validate the icon name.
    pub fn set_icon(&self, path: &RelativePath, icon: Option<&str>) -> Result<()> {
        icons::set_icon(&self.conn(), path, icon).map_err(|e| self.db_error(e))
    }

    /// The connection, waiting while another thread has a batch open
    /// (spec 05): the default, for writes and what decides them.
    pub(crate) fn conn(&self) -> ConnectionGuard<'_> {
        self.conn.lock()
    }

    /// The connection for what a screen lists: it does not wait for a batch
    /// (see [`SharedConnection::read`]).
    pub(crate) fn read_conn(&self) -> ReadGuard<'_> {
        self.conn.read()
    }

    /// Index update for a change already done on disk. The disk is the truth:
    /// a failure here is logged and the operation still stands; the next scan
    /// fixes the index (spec 01, guarantee 5).
    pub(crate) fn update_index_after_disk(
        &self,
        update: impl FnOnce(&mut Connection) -> rusqlite::Result<()>,
    ) {
        let updated = update(&mut self.conn());
        self.log_index_failure(updated);
    }

    /// The end of [`Self::update_index_after_disk`], for who already holds
    /// the connection.
    pub(crate) fn log_index_failure(&self, updated: rusqlite::Result<()>) {
        if let Err(error) = updated {
            log::warn!(
                "index update failed after a disk change: {}",
                self.db_error(error)
            );
        }
    }

    pub(crate) fn db_error(&self, source: rusqlite::Error) -> Error {
        Error::database(&self.db_path, source)
    }

    /// The workspace directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `.folio/tmp/`, where new files are born (spec 01, guarantee 2).
    pub(crate) fn tmp_dir(&self) -> &Path {
        self.guard.tmp_dir()
    }
}

#[cfg(test)]
mod tests;
