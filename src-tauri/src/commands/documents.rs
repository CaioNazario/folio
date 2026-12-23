//! Opening documents in the Reader (specs 06 and 07).

use folio_core::Error;
use folio_core::display::{
    DisplayText, DocumentProperties, DocumentView, ExternalLinkPrompt, LinkTarget, MarkdownContent,
    external_link_host,
};
use folio_core::recents::ReadingPosition;
use tauri::ipc::Response;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use super::{CommandResult, bridged, with_workspace};
use crate::state::AppState;

/// Records that the Reader is showing the document now (spec 06): it goes
/// to the top of the recents. Invalid documents are ignored.
#[tauri::command]
pub fn record_opened(state: State<'_, AppState>, id: Uuid) -> CommandResult<()> {
    with_workspace(&state, |workspace| workspace.record_opened(id))
}

/// The text of a TXT document, cut past 10 MB (spec 07).
#[tauri::command]
pub fn get_text_content(state: State<'_, AppState>, id: Uuid) -> CommandResult<DisplayText> {
    with_workspace(&state, |workspace| workspace.text_content(id))
}

/// The document with what the view shows around the stage: breadcrumb,
/// derived badge, conversion targets and where the user stopped.
#[tauri::command]
pub fn open_document(state: State<'_, AppState>, id: Uuid) -> CommandResult<DocumentView> {
    with_workspace(&state, |workspace| workspace.document_view(id))
}

/// Everything Folio knows about a document, for the Properties dialog:
/// file, format metadata and conversions (spec 07).
#[tauri::command]
pub fn get_properties(state: State<'_, AppState>, id: Uuid) -> CommandResult<DocumentProperties> {
    with_workspace(&state, |workspace| workspace.document_properties(id))
}

/// The HTML of a Markdown document, sanitized and with its images resolved.
#[tauri::command]
pub fn get_markdown_content(
    state: State<'_, AppState>,
    id: Uuid,
) -> CommandResult<MarkdownContent> {
    with_workspace(&state, |workspace| workspace.markdown_content(id))
}

/// Follows a link clicked inside the document `id` (spec 07, Links): the
/// core says what it leads to. It opens nothing: an external target goes
/// back for the UI to confirm with the user first.
#[tauri::command]
pub fn follow_link(
    state: State<'_, AppState>,
    id: Uuid,
    href: String,
) -> CommandResult<LinkTarget> {
    with_workspace(&state, |workspace| workspace.resolve_link(id, &href))
}

/// Asks the user, in a native dialog no script in the webview can answer,
/// before an external link leaves the app (spec 07, "Diálogo Abrir link
/// externo?"). The core resolves the link again: only an `External` target is
/// asked about, and only a confirmed one opens, in the system browser or mail
/// app, so the webview never gets the opener.
#[tauri::command]
pub fn open_external_link(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Uuid,
    href: String,
    prompt: ExternalLinkPrompt,
) -> CommandResult<()> {
    let target = with_workspace(&state, |workspace| workspace.resolve_link(id, &href))?;
    if let LinkTarget::External { url } = target {
        ask_to_open(&app, &prompt, url);
    }
    Ok(())
}

/// Shows the native confirmation for `url` and opens it if the user agrees.
fn ask_to_open(app: &AppHandle, prompt: &ExternalLinkPrompt, url: String) {
    let handle = app.clone();
    app.dialog()
        .message(confirmation_text(prompt, &url))
        .title(&prompt.title)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            prompt.open.clone(),
            prompt.cancel.clone(),
        ))
        .show(move |confirmed| {
            if confirmed {
                open_external(&handle, &url);
            }
        });
}

/// The body of the confirmation: the words from the UI, then the host and the
/// full address, both from the backend.
fn confirmation_text(prompt: &ExternalLinkPrompt, url: &str) -> String {
    match external_link_host(url) {
        Some(host) => format!("{}\n\n{host}\n\n{url}", prompt.body),
        None => format!("{}\n\n{url}", prompt.body),
    }
}

fn open_external(app: &AppHandle, url: &str) {
    if let Err(error) = app.opener().open_url(url, None::<&str>) {
        log::warn!("cannot open external link: {error}");
    }
}

/// Where the user stopped in the document, saved when leaving it (spec 06).
#[tauri::command]
pub fn save_position(
    state: State<'_, AppState>,
    id: Uuid,
    position: ReadingPosition,
) -> CommandResult<()> {
    with_workspace(&state, |workspace| workspace.save_position(id, position))
}

/// The bytes of a PDF or DOCX for the stage, as raw binary over the bridge
/// (spec 07, "Exibição"): no JSON, no base64. `password` opens a protected
/// DOCX; a PDF goes as it is, since pdf.js asks for its password. Runs off
/// the main thread: a large file must not freeze the window.
#[tauri::command(async)]
pub fn get_document_bytes(
    state: State<'_, AppState>,
    id: Uuid,
    password: Option<String>,
) -> CommandResult<Response> {
    let bytes = with_workspace(&state, |workspace| {
        workspace.document_bytes(id, password.as_deref())
    })?;
    Ok(Response::new(bytes))
}

/// The cover of a document as raw JPEG bytes, empty when it has none. Made
/// on a blocking thread: a first render must not freeze the window.
#[tauri::command]
pub async fn document_cover(state: State<'_, AppState>, id: Uuid) -> CommandResult<Response> {
    let workspace = state
        .workspace()
        .ok_or(Error::NoWorkspaceOpen)
        .map_err(bridged)?;
    let made = tauri::async_runtime::spawn_blocking(move || {
        let cover = workspace.document_cover(id);
        crate::memory::release_free_memory();
        cover
    });
    let cover = made.await.map_err(|error| {
        log::warn!("the cover task failed: {error}");
        bridged(Error::Unreadable)
    })?;
    Ok(Response::new(cover.map_err(bridged)?.unwrap_or_default()))
}
