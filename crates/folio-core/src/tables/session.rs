//! A table open in the workspace: what was learned of it and the counting
//! that runs behind it (spec 12, "Leitura em pedaços").

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use uuid::Uuid;

use super::TableLimits;
use super::index::{Index, count};
use super::probe::Probe;
use crate::documents::file_facts::FileFacts;
use crate::sheets::SheetSession;

/// Whether the first row is a header, and where that came from.
#[derive(Debug, Clone, Copy)]
pub struct Header {
    pub has_header: bool,
    pub guessed: bool,
}

/// An open table.
pub struct TableSession {
    pub path: PathBuf,
    pub probe: Probe,
    /// What the file was like when it was opened.
    pub facts: FileFacts,
    pub limits: TableLimits,
    pub has_header: AtomicBool,
    /// The header choice came from the guess, not from the user.
    pub header_guessed: AtomicBool,
    pub index: Arc<Mutex<Index>>,
    cancel: Arc<AtomicBool>,
    /// The row count went to the metadata.
    pub rows_recorded: AtomicBool,
}

impl TableSession {
    /// Opens the table and starts counting its records in the background.
    pub fn start(
        path: PathBuf,
        probe: Probe,
        facts: FileFacts,
        limits: TableLimits,
        header: Header,
    ) -> Self {
        let index = Arc::new(Mutex::new(Index::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let session = Self {
            path,
            probe,
            facts,
            limits,
            has_header: AtomicBool::new(header.has_header),
            header_guessed: AtomicBool::new(header.guessed),
            index: index.clone(),
            cancel: cancel.clone(),
            rows_recorded: AtomicBool::new(false),
        };
        let (path, layout, start) = (
            session.path.clone(),
            session.probe.layout(),
            session.probe.first_record,
        );
        std::thread::spawn(move || count(&path, layout, start, limits, &cancel, &index));
        session
    }

    /// The rows one request gives out of `count` asked, by the columns the
    /// table opened with (spec 12).
    pub fn chunk_rows(&self, count: u32) -> u32 {
        let width = u32::try_from(self.probe.columns).unwrap_or(u32::MAX);
        self.limits.chunk_rows(count, width)
    }

    pub fn has_header(&self) -> bool {
        self.has_header.load(Ordering::Relaxed)
    }

    /// What the counting has found so far.
    pub fn progress(&self) -> Index {
        self.index
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Drop for TableSession {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// The tables open in a workspace, by document.
pub struct TableSessions {
    open: Mutex<HashMap<Uuid, Arc<TableSession>>>,
    sheets: Mutex<HashMap<Uuid, Arc<SheetSession>>>,
    limits: Mutex<TableLimits>,
}

impl TableSessions {
    /// The sizes the tables are read with.
    pub fn limits(&self) -> TableLimits {
        *self.limits.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the sizes, so tests can make them small.
    #[cfg(test)]
    pub fn use_limits(&self, limits: TableLimits) {
        *self.limits.lock().unwrap_or_else(PoisonError::into_inner) = limits;
    }

    /// Keeps `session` for `id`; the one it replaces stops counting.
    pub fn insert(&self, id: Uuid, session: TableSession) -> Arc<TableSession> {
        let session = Arc::new(session);
        self.lock().insert(id, session.clone());
        session
    }

    pub fn get(&self, id: Uuid) -> Option<Arc<TableSession>> {
        self.lock().get(&id).cloned()
    }

    /// Drops the table of `id`: a CSV stops its counting, a spreadsheet lets
    /// go of its bytes.
    pub fn remove(&self, id: Uuid) {
        self.lock().remove(&id);
        self.lock_sheets().remove(&id);
    }

    /// Keeps the spreadsheet `session` for `id`.
    pub fn insert_sheet(&self, id: Uuid, session: SheetSession) -> Arc<SheetSession> {
        let session = Arc::new(session);
        self.lock_sheets().insert(id, session.clone());
        session
    }

    pub fn get_sheet(&self, id: Uuid) -> Option<Arc<SheetSession>> {
        self.lock_sheets().get(&id).cloned()
    }

    fn lock_sheets(&self) -> std::sync::MutexGuard<'_, HashMap<Uuid, Arc<SheetSession>>> {
        self.sheets.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<Uuid, Arc<TableSession>>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Default for TableSessions {
    fn default() -> Self {
        Self {
            open: Mutex::default(),
            sheets: Mutex::default(),
            limits: Mutex::new(TableLimits::default()),
        }
    }
}
