//! The operations on tables: open, read rows, choose the header, close
//! (spec 12, "Commands").

use std::io;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use uuid::Uuid;

use super::chunk::{self, Anchors, Chunk};
use super::header::{column_names, looks_like_header};
use super::index::Index;
use super::probe::probe;
use super::session::{Header, TableSession};
use super::{TableInfo, TableRows};
use crate::documents::Format;
use crate::documents::file_facts::FileFacts;
use crate::readers::ReadError;
use crate::sheets::is_spreadsheet;
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// Opens the table `id`, and starts counting its rows.
    pub fn open_table(&self, id: Uuid) -> Result<TableInfo> {
        if is_spreadsheet(self.shown_document(id)?.format) {
            return self.open_spreadsheet(id);
        }
        let session = self.start_table(id)?;
        self.table_info(id, &session)
    }

    /// `count` data rows from data row `start`, as the counting stands.
    pub fn table_rows(&self, id: Uuid, start: u32, count: u32) -> Result<TableRows> {
        if is_spreadsheet(self.shown_document(id)?.format) {
            return self.spreadsheet_rows(id, start, count);
        }
        let session = self.table_session(id)?;
        let count = session.chunk_rows(count);
        let rows = rows_of(id, &session, u64::from(start), u64::from(count))?;
        self.record_rows_once(id, &session, &rows)?;
        Ok(rows)
    }

    /// When the counting is complete, keeps its total in the metadata, once.
    fn record_rows_once(&self, id: Uuid, session: &TableSession, rows: &TableRows) -> Result<()> {
        let done = rows.complete && session.progress().failed_after.is_none();
        if !done || session.rows_recorded.swap(true, Ordering::Relaxed) {
            return Ok(());
        }
        self.record_table_rows(id, &session.facts, rows.counted)
    }

    /// The open table of `id`, which is opened first when it is not.
    fn table_session(&self, id: Uuid) -> Result<Arc<TableSession>> {
        match self.tables.get(id) {
            Some(session) => self.unchanged(id, session),
            None => self.start_table(id),
        }
    }

    /// `session`, as long as its file is as it was when it was opened.
    fn unchanged(&self, id: Uuid, session: Arc<TableSession>) -> Result<Arc<TableSession>> {
        if session.facts.still_match(&session.path)? {
            return Ok(session);
        }
        self.tables.remove(id);
        Err(Error::DocumentChanged(id))
    }

    /// Says whether the first row of the table `id` is a header; the choice
    /// is kept for the next openings.
    pub fn set_table_header(&self, id: Uuid, has_header: bool) -> Result<TableInfo> {
        if is_spreadsheet(self.shown_document(id)?.format) {
            return self.set_spreadsheet_header(id, has_header);
        }
        let session = self.table_session(id)?;
        self.save_table_header(id, has_header)?;
        session.has_header.store(has_header, Ordering::Relaxed);
        session.header_guessed.store(false, Ordering::Relaxed);
        self.table_info(id, &session)
    }

    /// Closes the table `id`: its counting stops and its index is dropped.
    pub fn close_table(&self, id: Uuid) {
        self.tables.remove(id);
    }

    fn start_table(&self, id: Uuid) -> Result<Arc<TableSession>> {
        let (doc, _file, path) = self.open_shown(id)?;
        if doc.format != Format::Csv {
            return Err(Error::InvalidDocument(id.into()));
        }
        let limits = self.tables.limits();
        let tsv = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("tsv"));
        let probe = probe(&path, tsv, limits).map_err(|e| read_failed(id, &e))?;
        let facts = FileFacts::read(&path)?;
        let header = self.header_of(id, &probe.first_row)?;
        let session = TableSession::start(path, probe, facts, limits, header);
        Ok(self.tables.insert(id, session))
    }

    fn header_of(&self, id: Uuid, first_row: &[String]) -> Result<Header> {
        let choice = self.table_header_choice(id)?;
        Ok(Header {
            has_header: choice.unwrap_or_else(|| looks_like_header(first_row)),
            guessed: choice.is_none(),
        })
    }

    fn table_info(&self, id: Uuid, session: &TableSession) -> Result<TableInfo> {
        let has_header = session.has_header();
        let probe = &session.probe;
        Ok(TableInfo {
            encoding: Some(probe.encoding),
            separator: Some(probe.separator),
            has_header,
            header_guessed: session.header_guessed.load(Ordering::Relaxed),
            columns: column_names(&probe.first_row, has_header, probe.columns),
            rows: rows_of(id, session, 0, u64::from(session.chunk_rows(u32::MAX)))?,
            position: self.position(id)?,
            sheets: None,
            sheet: None,
            sheet_too_large: None,
            sheet_look: None,
            header_cell_metadata: None,
        })
    }
}

/// `count` data rows from data row `start`.
fn rows_of(id: Uuid, session: &TableSession, start: u64, count: u64) -> Result<TableRows> {
    let header = u64::from(session.has_header());
    let progress = session.progress();
    let chunk =
        read_chunk(session, &progress, start + header, count).map_err(|e| read_failed(id, &e))?;
    let data_row = |record: u64| u32::try_from(record.saturating_sub(header)).unwrap_or(u32::MAX);
    Ok(TableRows {
        rows: chunk.rows,
        counted: data_row(progress.records),
        complete: progress.complete,
        failed_after_row: chunk.failed_after.map(data_row),
    })
}

/// `count` records from record `start`, using what the counting found.
fn read_chunk(
    session: &TableSession,
    progress: &Index,
    start: u64,
    count: u64,
) -> io::Result<Chunk> {
    let anchors = Anchors {
        first: session.probe.first_record,
        list: &progress.anchors,
    };
    let layout = session.probe.layout();
    chunk::read(&session.path, layout, anchors, start, count, session.limits)
}

fn read_failed(id: Uuid, error: &io::Error) -> Error {
    Error::read_document(id.into(), ReadError::Failed(error.to_string()))
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
