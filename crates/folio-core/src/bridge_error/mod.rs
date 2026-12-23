//! Errors as they cross the bridge to the UI (Design spec 11, "O backend
//! não devolve texto"): one variant per error, tagged by `kind`, carrying
//! only the data the message needs. Technical details stay in the log.
//!
//! The enum is here; `convert` maps each core [`crate::Error`] onto it.

use serde::Serialize;
use ts_rs::TS;

use crate::documents::Format;
use crate::paths::InvalidRelativePath;
use crate::workspace::InvalidName;

/// An [`Error`] as data the UI turns into a message in its own language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
#[ts(export, rename_all_fields = "camelCase")]
pub enum BridgeError {
    AlreadyExists {
        path: String,
        name: String,
    },
    NoAtomicSupport {
        path: String,
    },
    CopyMismatch {
        path: String,
    },
    NoWorkspaceOpen,
    ClipboardUnavailable,
    WorkspaceInUse,
    StorageAccessDenied,
    WorkspaceNotFound {
        path: String,
    },
    /// The inbox folder (spec 09) does not exist.
    InboxNotFound {
        path: String,
    },
    /// A file of the inbox is gone; `name` is its file name.
    InboxDocumentNotFound {
        name: String,
    },
    /// A file opened with the Folio is none of its formats; `name` is its
    /// file name.
    NotADocument {
        name: String,
    },
    ForbiddenRoot {
        path: String,
    },
    /// Everyone can write in the chosen directory.
    WorldWritableRoot {
        path: String,
    },
    /// `path` is the workspace the chosen directory is inside of.
    NestedWorkspace {
        path: String,
    },
    PermissionDenied {
        path: String,
    },
    /// `path` is the symlink found where the workspace keeps its state.
    UnsafeStateDir {
        path: String,
    },
    /// A destination chosen in the UI resolves outside the workspace.
    OutsideWorkspace,
    /// The path for a workspace is not one the user chose.
    PathNotChosen,
    /// `path` is relative to the workspace root.
    RelativeSymlink {
        path: String,
    },
    DocumentNotFound {
        id: String,
    },
    /// In this and the other reader errors, `id` is the document id, or
    /// the file name of a file of the inbox, which has no id (spec 09).
    InvalidDocument {
        id: String,
    },
    /// The reader could not build the document; the reason goes to the log.
    ReadFailed {
        id: String,
    },
    /// The document is protected; the UI asks for its password.
    PasswordRequired {
        id: String,
    },
    WrongPassword {
        id: String,
    },
    /// The writer could not convert the document; the reason goes to the
    /// log.
    WriteFailed {
        id: String,
    },
    /// The user cancelled the conversion: a toast, not an error message.
    ConversionCancelled {
        id: String,
    },
    /// The document cannot be converted to `target` in this version.
    ConversionUnavailable {
        id: String,
        target: Format,
    },
    /// The Folio trash has no item `id` (spec 11).
    TrashItemNotFound {
        id: String,
    },
    InvalidPosition,
    MoveIntoItself,
    /// The file is above the size the core reads; `limit` is that size, in
    /// bytes, for the UI to format.
    TooLarge {
        limit: u64,
    },
    /// The app that owns the file did not let the Folio read it.
    Unreadable,
    InvalidName {
        reason: InvalidName,
    },
    InvalidFontName,
    InvalidPath {
        reason: InvalidRelativePath,
    },
    NewerDatabase {
        path: String,
    },
    /// A SQLite error on the database file at `path`; its detail goes to the
    /// log.
    Database {
        path: String,
    },
    /// An operating system error; its detail goes to the log.
    Io {
        path: String,
    },
    /// The image is above the pixel limit; `max_megapixels` is that limit.
    ImageTooLarge {
        max_megapixels: u32,
    },
    /// The sheet is above the cell limit; `max_cells` is that limit.
    SheetTooLarge {
        max_cells: u32,
    },
    /// The file of a table changed while it was open; `id` is the document.
    /// The book is locked by DRM (spec 14); `id` is the document.
    DrmProtected {
        id: String,
    },
    /// The document is protected in a way Folio does not open yet (spec
    /// 12: the password of an ODS); `id` is the document.
    UnsupportedProtection {
        id: String,
    },
    DocumentChanged {
        id: String,
    },
    /// Only EPUB books take annotations; `id` is the document.
    AnnotationsUnsupported {
        id: String,
    },
    AnnotationNotFound {
        id: String,
    },
    InvalidAnnotationRange,
    /// The quote is blank or above `max` characters.
    InvalidQuote {
        max: u32,
    },
    NoteTooLong {
        max: u32,
    },
}

mod convert;
#[cfg(test)]
mod tests;
