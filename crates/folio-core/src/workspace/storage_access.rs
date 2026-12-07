//! Whether the Folio may use the public Documents folder (spec 03, "Workspace
//! no Android"). The Android system answers; the core only names the states.

/// The state of "All files access", as the UI receives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export)]
pub enum StorageAccess {
    /// Android 11 or newer, with the permission.
    Granted,
    /// Android 11 or newer, without it.
    Denied,
    /// Desktop, and Android 7 to 10: the permission does not exist.
    Unsupported,
}
