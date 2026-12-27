//! Reading in the background the metadata the library still lacks (spec 17,
//! "Metadados sem espera").

use std::panic::{AssertUnwindSafe, catch_unwind};

use rusqlite::Row;
use uuid::Uuid;

use crate::documents::file_facts::FileFacts;
use crate::documents::index::{COLUMNS, document_row};
use crate::metadata::{FIELDS, FRESH_JOIN, has_extractor, unread};
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// Reads the metadata still missing, one file at a time, on the caller's
    /// thread. `cancelled` is asked before each file; `report` hears that
    /// there is something new, at most once a second and at the end.
    pub fn read_missing_metadata(
        &self,
        cancelled: &dyn Fn() -> bool,
        report: &dyn Fn(),
    ) -> Result<()> {
        let read = |id| self.document_metadata(id).map(drop);
        self.read_queue(&read, cancelled, report)
    }

    /// [`Self::read_missing_metadata`] with the reader of one document.
    fn read_queue(
        &self,
        read: &dyn Fn(Uuid) -> Result<()>,
        cancelled: &dyn Fn() -> bool,
        report: &dyn Fn(),
    ) -> Result<()> {
        let mut reports = Reports::new(report);
        for id in self.metadata_queue()? {
            if cancelled() {
                break;
            }
            if self.read_one(read, id) {
                reports.changed(self.clock.now_millis());
            }
        }
        reports.finish();
        Ok(())
    }

    /// Reads one document of the queue, and tells whether it did. A content that
    /// cannot be read, or a panic of its reader, goes to the log and is
    /// remembered; a file or a database out of reach is only logged.
    fn read_one(&self, read: &dyn Fn(Uuid) -> Result<()>, id: Uuid) -> bool {
        // Taken before the reading: a file that changes meanwhile is read again.
        let facts = self.file_facts_of(id);
        if let Ok(facts) = &facts {
            // Its row would never match the index: it waits to be indexed again.
            if self.changed_since_index(id, facts) {
                return false;
            }
            self.record_attempt_of(id, facts);
        }
        match catch_unwind(AssertUnwindSafe(|| read(id))) {
            Ok(Ok(())) => return true,
            Ok(Err(error)) => self.note_failure(id, facts, &error),
            Err(_) => {
                log::warn!("the reader of the metadata of {id} panicked");
                self.remember_unreadable(id, facts);
            }
        }
        false
    }

    fn changed_since_index(&self, id: Uuid, facts: &FileFacts) -> bool {
        let on_disk = (facts.size, facts.modified_at);
        self.document(id)
            .is_ok_and(|doc| (doc.size, doc.modified_at) != on_disk)
    }

    fn note_failure(&self, id: Uuid, facts: Result<FileFacts>, error: &Error) {
        log::warn!("cannot read the metadata of {id}: {error}");
        if !matches!(error, Error::Io { .. } | Error::Database { .. }) {
            return self.remember_unreadable(id, facts);
        }
        if let Err(error) = self.forget_attempt(id) {
            log::warn!("cannot forget the reading of {id}: {error}");
        }
    }

    fn remember_unreadable(&self, id: Uuid, facts: Result<FileFacts>) {
        let remembered = facts.and_then(|facts| self.record_unreadable(id, &facts));
        if let Err(error) = remembered {
            log::warn!("cannot remember the failure of {id}: {error}");
        }
    }

    fn record_attempt_of(&self, id: Uuid, facts: &FileFacts) {
        if let Err(error) = self.record_attempt(id, facts) {
            log::warn!("cannot remember the reading of {id}: {error}");
        }
    }

    fn file_facts_of(&self, id: Uuid) -> Result<FileFacts> {
        let path = self.document(id)?.path;
        FileFacts::read(&path.resolve(self.root()))
    }

    /// The documents whose metadata has to be read, by path.
    fn metadata_queue(&self) -> Result<Vec<Uuid>> {
        let sql = format!(
            "SELECT {COLUMNS}, {FIELDS} FROM documents {FRESH_JOIN}
             WHERE missing_since IS NULL AND valid AND NOT protected
             ORDER BY path"
        );
        let conn = self.conn();
        let rows = || -> rusqlite::Result<Vec<Option<Uuid>>> {
            conn.prepare(&sql)?.query_map([], unread_id)?.collect()
        };
        let ids = rows().map_err(|e| self.db_error(e))?;
        Ok(ids.into_iter().flatten().collect())
    }
}

/// The least time between two reports of the queue.
const REPORT_INTERVAL_MILLIS: i64 = 1_000;

/// Tells `report` about the documents the queue reads, without flooding it.
struct Reports<'a> {
    report: &'a dyn Fn(),
    reported_at: Option<i64>,
    unreported: bool,
}

impl<'a> Reports<'a> {
    fn new(report: &'a dyn Fn()) -> Self {
        Self {
            report,
            reported_at: None,
            unreported: false,
        }
    }

    /// A document was read at `now`.
    fn changed(&mut self, now: i64) {
        self.unreported = true;
        // A clock set back counts as the interval gone by.
        let too_soon = self
            .reported_at
            .is_some_and(|at| (0..REPORT_INTERVAL_MILLIS).contains(&(now - at)));
        if too_soon {
            return;
        }
        (self.report)();
        self.reported_at = Some(now);
        self.unreported = false;
    }

    /// The queue ended: what was not reported yet is reported now.
    fn finish(self) {
        if self.unreported {
            (self.report)();
        }
    }
}

/// The id of a row of the queue's query, when its metadata is still to be read.
fn unread_id(row: &Row<'_>) -> rusqlite::Result<Option<Uuid>> {
    let doc = document_row(row)?;
    let queued = has_extractor(doc.format) && unread(row)?;
    Ok(queued.then_some(doc.id))
}

#[cfg(test)]
mod tests;
