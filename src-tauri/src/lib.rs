#[macro_use]
mod commands;
mod memory;
mod navigation;
mod staging;
mod state;
mod storage;

use tauri::ipc::Invoke;
use tauri::{App, Manager, RunEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(all(unix, not(target_os = "android")))]
    refuse_root();
    // Before any thread allocates (spec 08, "Execução").
    memory::tune_allocator();
    let context = tauri::generate_context!();
    #[cfg(target_os = "linux")]
    set_window_class(&context.config().identifier);
    platform_plugins(tauri::Builder::default())
        .plugin(navigation::guard())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(setup)
        .invoke_handler(commands())
        .build(context)
        .expect("error while building tauri application")
        .run(on_run_event);
}

/// A cover still being drawn must not count against its document (spec 17).
fn on_run_event(_app: &tauri::AppHandle, event: RunEvent) {
    if let RunEvent::Exit = event {
        folio_core::covers::stop_making_covers();
    }
}

/// The plugins only one platform has.
fn platform_plugins(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    // First, as the plugin asks: a second start only focuses this window
    // (spec 03, "Abertura"), so two windows never share a workspace.
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        focus_main_window(app)
    }));
    // Opens the content:// URIs of the file picker (specs/09-entrada.md).
    #[cfg(target_os = "android")]
    let builder = builder.plugin(tauri_plugin_fs::init());
    // Asks the system for "All files access" (spec 03, "Workspace no Android").
    #[cfg(target_os = "android")]
    let builder = builder.plugin(storage::android::plugin());
    builder
}

/// Folio does not run as root (spec 03, "Ao iniciar o app"): it would leave
/// root-owned files in the user's home and render documents as root.
#[cfg(all(unix, not(target_os = "android")))]
fn refuse_root() {
    if !folio_core::privileges::is_root_user() {
        return;
    }
    eprintln!("Folio does not run as root (sudo). Start it as your own user.");
    std::process::exit(1);
}

/// Names the window class (the Wayland app id) after the identifier, before
/// GTK starts. GTK would take it from the binary name, `folio`, which is also
/// the class of Omarchy's file manager: the dock then mixed the two apps up.
#[cfg(target_os = "linux")]
fn set_window_class(identifier: &str) {
    glib::set_prgname(Some(identifier));
}

/// Brings the window forward, unminimized.
#[cfg(desktop)]
fn focus_main_window(app: &tauri::AppHandle) {
    let Some(window) = app.webview_windows().into_values().next() else {
        return;
    };
    if let Err(error) = window.unminimize().and_then(|()| window.set_focus()) {
        log::warn!("cannot focus the window: {error}");
    }
}

/// Every command the UI can invoke.
fn commands() -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    command_list!()
}

/// Logging in debug builds, then the app state the commands share.
fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        app.handle().plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .build(),
        )?;
    }
    app.manage(state::build(app.handle())?);
    Ok(())
}
