//! The webview never navigates away from the app (specs/07-reader.md,
//! "Segurança do webview"). Links are intercepted in the UI, but a click that
//! escapes those handlers must not take the main window to another page.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Runtime, Url};

/// The port of the Vite dev server, as in `devUrl` of `tauri.conf.json`.
const DEV_PORT: u16 = 1420;

/// Whether `url` is an address of the app itself.
pub fn is_app_url(url: &Url) -> bool {
    match (url.scheme(), url.host_str()) {
        ("tauri", Some("localhost")) => true,
        ("http" | "https", Some("tauri.localhost")) => true,
        ("http", Some("localhost")) => cfg!(debug_assertions) && url.port() == Some(DEV_PORT),
        _ => false,
    }
}

/// Plugin that denies every navigation to an address outside the app.
pub fn guard<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("navigation-guard")
        .on_navigation(|_webview, url| {
            let allowed = is_app_url(url);
            if !allowed {
                log::warn!(
                    "blocked navigation to {}",
                    url.origin().ascii_serialization()
                );
            }
            allowed
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        Url::parse(text).unwrap()
    }

    #[test]
    fn app_origins_are_allowed() {
        let urls = [
            "tauri://localhost/",
            "http://tauri.localhost/",
            "https://tauri.localhost/index.html",
        ];

        assert!(urls.iter().all(|text| is_app_url(&url(text))));
    }

    #[test]
    fn external_addresses_are_denied() {
        let urls = [
            "https://exemplo.org/",
            "http://tauri.localhost.exemplo.org/",
            "https://tauri.localhost@exemplo.org/",
            "tauri://exemplo.org/",
            "ftp://tauri.localhost/",
            "file:///etc/passwd",
            "data:text/html,<h1>x</h1>",
            "javascript:alert(1)",
            "about:blank",
            "http://localhost:8080/",
            "https://localhost:1420/",
        ];

        assert!(urls.iter().all(|text| !is_app_url(&url(text))));
    }

    #[test]
    fn dev_server_is_allowed_only_in_debug_builds() {
        let allowed = is_app_url(&url("http://localhost:1420/"));

        assert_eq!(allowed, cfg!(debug_assertions));
    }
}
