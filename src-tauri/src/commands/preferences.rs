//! Interface language, theme, fonts and library view (spec 02, `preferences`).

use folio_core::preferences::{Language, LibraryView, Preferences, Theme};
use tauri::State;

use super::{CommandResult, bridged};
use crate::state::AppState;

#[tauri::command]
pub fn get_preferences(state: State<'_, AppState>) -> CommandResult<Preferences> {
    state.services.global.preferences().map_err(bridged)
}

#[tauri::command]
pub fn set_language(state: State<'_, AppState>, language: Language) -> CommandResult<()> {
    state
        .services
        .global
        .set_language(language)
        .map_err(bridged)
}

#[tauri::command]
pub fn set_theme(state: State<'_, AppState>, theme: Theme) -> CommandResult<()> {
    state.services.global.set_theme(theme).map_err(bridged)
}

#[tauri::command]
pub fn set_library_view(state: State<'_, AppState>, view: LibraryView) -> CommandResult<()> {
    state
        .services
        .global
        .set_library_view(view)
        .map_err(bridged)
}

#[tauri::command]
pub fn set_interface_font(state: State<'_, AppState>, name: Option<String>) -> CommandResult<()> {
    state
        .services
        .global
        .set_interface_font(name.as_deref())
        .map_err(bridged)
}

#[tauri::command]
pub fn set_reading_font(state: State<'_, AppState>, name: Option<String>) -> CommandResult<()> {
    state
        .services
        .global
        .set_reading_font(name.as_deref())
        .map_err(bridged)
}

/// The installed font families; async, as loading them reads the disk.
#[tauri::command(async)]
pub fn list_fonts() -> CommandResult<Vec<String>> {
    Ok(folio_core::fonts::system_families())
}
