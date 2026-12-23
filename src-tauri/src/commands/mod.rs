//! Tauri commands: thin wrappers that deserialize, call `folio-core` and
//! return its result. Errors cross the bridge as `BridgeError` data; their
//! technical detail goes to the log.

/// Every command, for `tauri::generate_handler!`: a list, not logic, so it
/// lives in a macro and grows without one long function.
macro_rules! command_list {
    () => {
        tauri::generate_handler![
            $crate::commands::preferences::get_preferences,
            $crate::commands::preferences::set_interface_font,
            $crate::commands::preferences::set_reading_font,
            $crate::commands::preferences::list_fonts,
            $crate::commands::preferences::set_language,
            $crate::commands::preferences::set_theme,
            $crate::commands::workspace::get_default_workspace_dir,
            $crate::commands::workspace::pick_workspace_dir,
            $crate::commands::workspace::open_last_workspace,
            $crate::commands::workspace::open_workspace,
            $crate::commands::workspace::create_workspace,
            $crate::commands::storage::get_storage_access,
            $crate::commands::storage::request_storage_access,
            $crate::commands::storage::migrate_to_public_workspace,
            $crate::commands::library::list_dir,
            $crate::commands::library::list_library,
            $crate::commands::library::search_documents,
            $crate::commands::library::get_favorites,
            $crate::commands::library::toggle_favorite_document,
            $crate::commands::library::toggle_favorite_dir,
            $crate::commands::library::get_recent_documents,
            $crate::commands::library::get_workspace_summary,
            $crate::commands::dirs::create_project,
            $crate::commands::dirs::rename_dir,
            $crate::commands::dirs::trash_dir,
            $crate::commands::dirs::set_dir_icon,
            $crate::commands::sharing::show_dir_in_folder,
            $crate::commands::documents::record_opened,
            $crate::commands::documents::get_text_content,
            $crate::commands::documents::open_document,
            $crate::commands::documents::get_markdown_content,
            $crate::commands::documents::get_document_bytes,
            $crate::commands::documents::document_cover,
            $crate::commands::documents::get_properties,
            $crate::commands::documents::follow_link,
            $crate::commands::documents::open_external_link,
            $crate::commands::documents::save_position,
            $crate::commands::tables::open_table,
            $crate::commands::tables::table_rows,
            $crate::commands::tables::set_table_header,
            $crate::commands::tables::close_table,
            $crate::commands::epub::open_epub,
            $crate::commands::epub::epub_chapter,
            $crate::commands::epub::close_epub,
            $crate::commands::epub::set_epub_reading,
            $crate::commands::annotations::list_annotations,
            $crate::commands::annotations::add_annotation,
            $crate::commands::annotations::update_annotation,
            $crate::commands::annotations::delete_annotation,
            $crate::commands::document_ops::rename_document,
            $crate::commands::document_ops::trash_document,
            $crate::commands::sharing::show_document_in_folder,
            $crate::commands::sharing::copy_document_file,
            $crate::commands::sharing::drag_document_out,
            $crate::commands::document_ops::move_document,
            $crate::commands::inbox::show_inbox_file_in_folder,
            $crate::commands::conversion::convert_document,
            $crate::commands::conversion::cancel_conversion,
            $crate::commands::inbox::get_inbox_dir,
            $crate::commands::inbox::is_inbox_hidden,
            $crate::commands::inbox::pick_inbox_dir,
            $crate::commands::inbox::set_inbox_dir,
            $crate::commands::inbox::list_inbox,
            $crate::commands::inbox::move_from_inbox,
            $crate::commands::inbox::import_documents,
            $crate::commands::inbox::receive_opened,
            $crate::commands::inbox::get_last_destination,
            $crate::commands::inbox::trash_from_inbox,
            $crate::commands::trash::list_trash,
            $crate::commands::trash::restore_from_trash,
            $crate::commands::trash::empty_trash,
            $crate::commands::inbox::get_destinations,
            $crate::commands::inbox::get_inbox_text_content,
            $crate::commands::inbox::get_inbox_markdown_content,
            $crate::commands::inbox::get_inbox_document_bytes,
        ]
    };
}

pub mod annotations;
pub mod conversion;
pub mod dirs;
pub mod document_ops;
pub mod documents;
pub mod epub;
pub mod inbox;
pub mod library;
pub mod preferences;
pub mod sharing;
pub mod storage;
pub mod tables;
pub mod trash;
pub mod workspace;

use folio_core::Error;
use folio_core::bridge_error::BridgeError;
use folio_core::workspace::Workspace;

use crate::state::AppState;

/// The result every command returns.
pub type CommandResult<T> = Result<T, BridgeError>;

/// Logs `error` in full and keeps only what the UI needs.
pub fn bridged(error: Error) -> BridgeError {
    log::warn!("command failed: {error}");
    BridgeError::from(&error)
}

/// Runs `action` on the open workspace, or fails with `NoWorkspaceOpen`.
pub fn with_workspace<T>(
    state: &AppState,
    action: impl FnOnce(&Workspace) -> folio_core::Result<T>,
) -> CommandResult<T> {
    let workspace = state
        .workspace()
        .ok_or(Error::NoWorkspaceOpen)
        .map_err(bridged)?;
    action(&workspace).map_err(bridged)
}
