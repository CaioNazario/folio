//! The table commands on spreadsheets (spec 12, "Commands"): the same as a
//! CSV's, with the sheet to read.

use std::borrow::Cow;
use std::sync::Arc;

use uuid::Uuid;

use super::Workbook;
use super::ods_count::ods_cells;
use super::session::{SheetSession, SheetState, SheetView};
use crate::documents::Format;
use crate::documents::file_facts::FileFacts;
use crate::readers::{ReadError, check_inflated, package_bytes};
use crate::recents::ReadingPosition;
use crate::size_limit::read_capped;
use crate::tables::{
    HeaderCellMetadata, TableCell, TableInfo, TableLimits, TableRows, column_names,
};
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// Opens the spreadsheet `id` on the sheet it shows first.
    pub(crate) fn open_spreadsheet(&self, id: Uuid) -> Result<TableInfo> {
        let session = self.sheet_session(id)?;
        self.sheet_info(id, &session)
    }

    /// `count` data rows of sheet `sheet` of the spreadsheet `id` from data
    /// row `start`; another sheet than the loaded one is loaded first.
    pub fn table_sheet_rows(
        &self,
        id: Uuid,
        sheet: u32,
        start: u32,
        count: u32,
    ) -> Result<TableRows> {
        let session = self.sheet_session(id)?;
        let mut state = session.lock();
        self.show_sheet(id, &mut state, sheet)?;
        let limits = self.tables.limits();
        rows_of_view(&state.view, start, count, limits)
    }

    /// `count` data rows of the loaded sheet of `id` from data row `start`.
    pub(crate) fn spreadsheet_rows(&self, id: Uuid, start: u32, count: u32) -> Result<TableRows> {
        let session = self.sheet_session(id)?;
        let limits = self.tables.limits();
        rows_of_view(&session.lock().view, start, count, limits)
    }

    /// Loads sheet `sheet` into `state`, unless it is the loaded one; the
    /// sheet loaded before is let go.
    fn show_sheet(&self, id: Uuid, state: &mut SheetState, sheet: u32) -> Result<()> {
        if state.view.sheet == sheet {
            return Ok(());
        }
        state.view = self.load_sheet(id, &mut state.workbook, sheet)?;
        Ok(())
    }

    /// Opens the spreadsheet `id` on `sheet` (or the sheet it shows first),
    /// decrypted with `password` when protected (spec 12, "Commands").
    pub fn open_table_as(
        &self,
        id: Uuid,
        sheet: Option<u32>,
        password: Option<&str>,
    ) -> Result<TableInfo> {
        let session = match self.tables.get_sheet(id) {
            Some(session) => self.sheet_unchanged(id, session)?,
            None => self.start_spreadsheet(id, password)?,
        };
        if let Some(sheet) = sheet {
            self.show_sheet(id, &mut session.lock(), sheet)?;
        }
        self.sheet_info(id, &session)
    }

    /// Opens sheet `sheet` of the spreadsheet `id`.
    pub fn open_table_sheet(&self, id: Uuid, sheet: u32) -> Result<TableInfo> {
        let session = self.sheet_session(id)?;
        self.show_sheet(id, &mut session.lock(), sheet)?;
        self.sheet_info(id, &session)
    }

    /// Says whether the first row of the loaded sheet of `id` is a header;
    /// the choice is kept for that sheet.
    pub(crate) fn set_spreadsheet_header(&self, id: Uuid, has_header: bool) -> Result<TableInfo> {
        let session = self.sheet_session(id)?;
        {
            let mut state = session.lock();
            self.save_sheet_header(id, state.view.sheet, has_header)?;
            state.view.has_header = has_header;
            state.view.header_guessed = false;
        }
        self.sheet_info(id, &session)
    }

    /// The open spreadsheet `id`, which is opened first when it is not.
    fn sheet_session(&self, id: Uuid) -> Result<Arc<SheetSession>> {
        match self.tables.get_sheet(id) {
            Some(session) => self.sheet_unchanged(id, session),
            None => self.start_spreadsheet(id, None),
        }
    }

    /// `session`, as long as its file is as it was when it was opened.
    fn sheet_unchanged(&self, id: Uuid, session: Arc<SheetSession>) -> Result<Arc<SheetSession>> {
        if session.facts.still_match(&session.path)? {
            return Ok(session);
        }
        self.tables.remove(id);
        Err(Error::DocumentChanged(id))
    }

    fn start_spreadsheet(&self, id: Uuid, password: Option<&str>) -> Result<Arc<SheetSession>> {
        let (doc, file, path) = self.open_valid(id)?;
        // `office-crypto` decrypts the Office container, not the ODF one.
        if doc.protected && doc.format == Format::Ods {
            return Err(Error::UnsupportedProtection(id));
        }
        let bytes = read_capped(file, &path, self.tables.limits().max_package_bytes)?;
        let bytes = self.package_of(id, doc.format, bytes, password)?;
        let facts = FileFacts::read(&path)?;
        let mut workbook = Workbook::open(bytes, doc.format).map_err(|e| read_failed(id, e))?;
        let sheet = self.saved_sheet(id, &workbook)?;
        let sheet = sheet
            .or_else(|| workbook.first_sheet())
            .ok_or_else(|| no_sheet(id))?;
        let view = self.load_sheet(id, &mut workbook, sheet)?;
        let session = SheetSession::new(path, facts, SheetState { workbook, view });
        Ok(self.tables.insert_sheet(id, session))
    }

    /// The package of the spreadsheet `bytes`, decrypted with `password`
    /// when protected, and checked against the limits before `calamine`
    /// reads it. Only one copy of the bytes is kept.
    fn package_of(
        &self,
        id: Uuid,
        format: Format,
        bytes: Vec<u8>,
        password: Option<&str>,
    ) -> Result<Vec<u8>> {
        let decrypted = match package_bytes(&bytes, password).map_err(|e| read_failed(id, e))? {
            Cow::Owned(decrypted) => Some(decrypted),
            Cow::Borrowed(_) => None,
        };
        let bytes = decrypted.unwrap_or(bytes);
        let limits = self.tables.limits();
        check_inflated(&bytes, limits.max_package_bytes).map_err(|e| read_failed(id, e))?;
        if format == Format::Ods {
            check_ods_cells(id, &bytes, limits)?;
        }
        Ok(bytes)
    }

    /// The saved position, if it is on `sheet`: a position on a sheet gone
    /// from the tabs starts at the first row of the one shown instead.
    fn position_in(&self, id: Uuid, sheet: u32) -> Result<Option<ReadingPosition>> {
        let saved = self.position(id)?;
        Ok(saved.filter(|p| matches!(p, ReadingPosition::Sheet { sheet: s, .. } if *s == sheet)))
    }

    /// The sheet of the saved position, if it is still a tab of `workbook`.
    fn saved_sheet(&self, id: Uuid, workbook: &Workbook) -> Result<Option<u32>> {
        let Some(ReadingPosition::Sheet { sheet, .. }) = self.position(id)? else {
            return Ok(None);
        };
        Ok(workbook
            .sheets()
            .iter()
            .any(|s| s.number == sheet)
            .then_some(sheet))
    }

    /// The sheet `sheet` of `workbook`, loaded, with its header.
    fn load_sheet(&self, id: Uuid, workbook: &mut Workbook, sheet: u32) -> Result<SheetView> {
        let grid = workbook
            .load(sheet, self.tables.limits())
            .map_err(|e| read_failed(id, e))?;
        let choice = self.sheet_header_choice(id, sheet)?;
        Ok(SheetView {
            sheet,
            has_header: choice.unwrap_or_else(|| grid.guess_header()),
            header_guessed: choice.is_none(),
            grid,
        })
    }

    fn sheet_info(&self, id: Uuid, session: &SheetSession) -> Result<TableInfo> {
        let state = session.lock();
        let view = &state.view;
        let limits = self.tables.limits();
        let (columns, header_cell_metadata) = header_of(view);
        Ok(TableInfo {
            encoding: None,
            separator: None,
            has_header: view.has_header,
            header_guessed: view.header_guessed,
            columns,
            rows: first_rows(view, limits),
            position: self.position_in(id, view.sheet)?,
            sheets: Some(state.workbook.sheets()),
            sheet: Some(view.sheet),
            sheet_too_large: view.grid.is_too_large().then_some(limits.max_sheet_cells),
            sheet_look: view.grid.look(),
            header_cell_metadata,
        })
    }
}

/// The rows `open_table` gives of `view`: as many as one request.
fn first_rows(view: &SheetView, limits: TableLimits) -> TableRows {
    sheet_rows(view, 0, limits.chunk_rows(u32::MAX, view.grid.width()))
}

/// The names of the columns of `view`: its first row, or A, B, C...; and the
/// metadata of the styled cells of that row, when it is the header.
fn header_of(view: &SheetView) -> (Vec<String>, Option<Vec<Option<HeaderCellMetadata>>>) {
    let first = view.grid.rows(0, 1).concat();
    let metadata = view.has_header.then(|| header_metadata(&first)).flatten();
    let texts: Vec<String> = first.into_iter().map(|cell| cell.text).collect();
    let names = column_names(&texts, view.has_header, view.grid.width() as usize);
    (names, metadata)
}

/// The metadata of each cell of the header `first`; none when no cell has a
/// style.
fn header_metadata(first: &[TableCell]) -> Option<Vec<Option<HeaderCellMetadata>>> {
    let metadata: Vec<_> = first.iter().map(cell_metadata).collect();
    metadata.iter().any(Option::is_some).then_some(metadata)
}

fn cell_metadata(cell: &TableCell) -> Option<HeaderCellMetadata> {
    Some(HeaderCellMetadata {
        kind: cell.kind,
        truncated: cell.truncated,
        style: cell.style?,
    })
}

/// `count` data rows of `view` from data row `start`; a sheet above the cell
/// limit has none to give.
fn rows_of_view(
    view: &SheetView,
    start: u32,
    count: u32,
    limits: TableLimits,
) -> Result<TableRows> {
    if view.grid.is_too_large() {
        let max_cells = limits.max_sheet_cells;
        return Err(Error::SheetTooLarge { max_cells });
    }
    let count = limits.chunk_rows(count, view.grid.width());
    Ok(sheet_rows(view, start, count))
}

/// `count` data rows of `view` from data row `start`.
fn sheet_rows(view: &SheetView, start: u32, count: u32) -> TableRows {
    let header = u32::from(view.has_header);
    TableRows {
        rows: view.grid.rows(start + header, count),
        counted: view.grid.height().saturating_sub(header),
        complete: true,
        failed_after_row: None,
    }
}

/// Refuses an ODS whose sheets would make `calamine` hold more cells than
/// the limit, before it reads them.
fn check_ods_cells(id: Uuid, bytes: &[u8], limits: TableLimits) -> Result<()> {
    let cells = ods_cells(bytes).map_err(|e| read_failed(id, e))?;
    if cells > u64::from(limits.max_sheet_cells) {
        let max_cells = limits.max_sheet_cells;
        return Err(Error::SheetTooLarge { max_cells });
    }
    Ok(())
}

fn read_failed(id: Uuid, error: ReadError) -> Error {
    Error::read_document(id.into(), error)
}

fn no_sheet(id: Uuid) -> Error {
    read_failed(id, ReadError::Failed("no sheet of cells".into()))
}

/// Whether `format` is read as a spreadsheet.
pub(crate) fn is_spreadsheet(format: Format) -> bool {
    matches!(format, Format::Xlsx | Format::Ods)
}
