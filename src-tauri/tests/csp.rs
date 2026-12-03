//! Locks the webview's CSP (specs/07-reader.md, "Segurança do webview").
//! Loosening a directive, or adding one, fails here, so the change is a
//! conscious, reviewed one: update the spec and this list together.

use serde_json::Value;
use std::collections::BTreeMap;

const RELEASE: [(&str, &str); 11] = [
    ("default-src", "'self'"),
    ("script-src", "'self'"),
    ("style-src", "'self' 'unsafe-inline'"),
    ("img-src", "'self' data: blob:"),
    ("font-src", "'self' data: blob:"),
    ("worker-src", "'self'"),
    ("connect-src", "'self' ipc: http://ipc.localhost"),
    ("object-src", "'none'"),
    ("frame-src", "'none'"),
    ("base-uri", "'none'"),
    ("form-action", "'none'"),
];

/// Only the Vite hot reload may widen `connect-src` in development.
const DEV_CONNECT: &str =
    "'self' ipc: http://ipc.localhost ws://localhost:1420 ws://localhost:1421";

fn directives(key: &str) -> BTreeMap<String, String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tauri.conf.json");
    let config: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let csp = config["app"]["security"][key]
        .as_object()
        .unwrap_or_else(|| panic!("app.security.{key} must be an object of directives"));
    csp.iter()
        .map(|(name, value)| (name.clone(), value.as_str().unwrap().to_string()))
        .collect()
}

fn expected(connect: Option<&str>) -> BTreeMap<String, String> {
    RELEASE
        .iter()
        .map(|&(name, value)| match (name, connect) {
            ("connect-src", Some(dev)) => (name.to_string(), dev.to_string()),
            _ => (name.to_string(), value.to_string()),
        })
        .collect()
}

#[test]
fn release_csp_matches_the_locked_directives() {
    assert_eq!(directives("csp"), expected(None));
}

#[test]
fn dev_csp_differs_only_in_the_hot_reload_connect_sources() {
    assert_eq!(directives("devCsp"), expected(Some(DEV_CONNECT)));
}
