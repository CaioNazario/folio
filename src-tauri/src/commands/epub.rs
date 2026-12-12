//! Reading EPUB books (spec 14).

use folio_core::epub::{EpubBook, EpubChapter, EpubReading};
use tauri::State;
use uuid::Uuid;

use super::{CommandResult, bridged, with_workspace};
use crate::state::AppState;

/// Opens a book: its chapters, its table of contents and where the user
/// stopped. The package stays in memory until `close_epub`.
#[tauri::command]
pub fn open_epub(state: State<'_, AppState>, id: Uuid) -> CommandResult<EpubBook> {
    with_workspace(&state, |workspace| workspace.open_epub(id))
}

/// A chapter of an open book, from 1: its sanitized body and its CSS.
#[tauri::command]
pub fn epub_chapter(
    state: State<'_, AppState>,
    id: Uuid,
    chapter: u32,
) -> CommandResult<EpubChapter> {
    with_workspace(&state, |workspace| workspace.epub_chapter(id, chapter))
}

/// Closes a book: its package is let go.
#[tauri::command]
pub fn close_epub(state: State<'_, AppState>, id: Uuid) -> CommandResult<()> {
    with_workspace(&state, |workspace| {
        workspace.close_epub(id);
        Ok(())
    })
}

/// Stores the reading preferences of EPUB, global to every book.
#[tauri::command]
pub fn set_epub_reading(state: State<'_, AppState>, reading: EpubReading) -> CommandResult<()> {
    state
        .services
        .global
        .set_epub_reading(reading)
        .map_err(bridged)
}
