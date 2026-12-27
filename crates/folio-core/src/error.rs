use std::io;
use std::path::{Path, PathBuf};

use crate::readers::ReadError;

/// The document a reader error is about: one of the workspace, by id, or
/// a file of the inbox, which has no id (spec 09).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentRef {
    Workspace(uuid::Uuid),
    Inbox(PathBuf),
}

impl From<uuid::Uuid> for DocumentRef {
    fn from(id: uuid::Uuid) -> Self {
        Self::Workspace(id)
    }
}

/// A workspace document's error compares to its id.
impl PartialEq<uuid::Uuid> for DocumentRef {
    fn eq(&self, id: &uuid::Uuid) -> bool {
        *self == Self::Workspace(*id)
    }
}

/// The id, or the file name of an inbox file: what the bridge sends.
impl std::fmt::Display for DocumentRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Workspace(id) => id.fmt(f),
            Self::Inbox(path) => path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .fmt(f),
        }
    }
}

/// Failures the core reports, kept distinct so the UI can explain the cause.
///
/// The messages are for logs only: the UI picks its own text per variant.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("an item with this name already exists: {0}")]
    AlreadyExists(PathBuf),
    #[error("filesystem cannot rename without overwriting: {0}")]
    NoAtomicSupport(PathBuf),
    #[error("copy does not match its source: {0}")]
    CopyMismatch(PathBuf),
    #[error("no workspace is open")]
    NoWorkspaceOpen,
    /// The reason is for the log only (spec 10, "Copiar arquivo").
    #[error("cannot serve the clipboard: {0}")]
    ClipboardUnavailable(String),
    #[error("workspace is already open in another window")]
    WorkspaceInUse,
    #[error("workspace not found: {0}")]
    WorkspaceNotFound(PathBuf),
    #[error("inbox folder not found: {0}")]
    InboxNotFound(PathBuf),
    #[error("file no longer in the inbox: {0}")]
    InboxDocumentNotFound(PathBuf),
    /// A file opened with the Folio that is none of its formats (spec 09).
    #[error("not a document: {0}")]
    NotADocument(PathBuf),
    /// The app that owns a file did not let the Folio read it (Android: no
    /// permission, a file only in the cloud). The detail goes to the log.
    #[error("the source app did not let the Folio read the file")]
    Unreadable,
    #[error("{0} cannot be a workspace: it is the system root or the home")]
    ForbiddenRoot(PathBuf),
    /// Every user of the machine can write in the directory (spec 03).
    #[error("{0} cannot be a workspace: everyone can write in it")]
    WorldWritableRoot(PathBuf),
    /// A path for a workspace that the user did not choose (spec 03, "Primeira
    /// execução"): not the default, not registered, not picked.
    #[error("not a workspace the user chose: {0}")]
    PathNotChosen(PathBuf),
    #[error("directory is inside the workspace {ancestor}")]
    NestedWorkspace { ancestor: PathBuf },
    /// `.folio`, or `tmp`, `lock` or `folio.db` inside it, is a symlink
    /// (spec 03, "Passos da abertura"): the state would land elsewhere.
    #[error("workspace state is a symlink: {0}")]
    UnsafeStateDir(PathBuf),
    /// A destination chosen in the UI resolves outside the workspace (spec 01,
    /// guarantee 8).
    #[error("destination is outside the workspace")]
    OutsideWorkspace,
    #[error("cannot read and write {0}")]
    PermissionDenied(PathBuf),
    /// Moving to the public Documents without all-files access (spec 03,
    /// "Workspace no Android").
    #[error("all-files access is not granted")]
    StorageAccessDenied,
    #[error("a symlink with a relative target cannot change directory: {0}")]
    RelativeSymlink(crate::paths::RelativePath),
    #[error("document not found: {0}")]
    DocumentNotFound(uuid::Uuid),
    #[error("document does not match its format: {0}")]
    InvalidDocument(DocumentRef),
    #[error("the reader could not build document {0}")]
    ReadFailed(DocumentRef),
    #[error("document {0} is protected by password")]
    PasswordRequired(DocumentRef),
    #[error("wrong password for document {0}")]
    WrongPassword(DocumentRef),
    #[error("conversion of {0} to {1:?} is not available")]
    ConversionUnavailable(uuid::Uuid, crate::documents::Format),
    #[error("conversion of document {0} was cancelled")]
    ConversionCancelled(uuid::Uuid),
    #[error("the writer could not convert document {0}")]
    WriteFailed(uuid::Uuid),
    /// A file above the size the core reads into memory (spec 07, "Arquivos
    /// grandes"); `limit` is that size, in bytes.
    #[error("the file is larger than {limit} bytes")]
    TooLarge { limit: u64 },
    /// The trash has no such item (spec 11), or its folder is not a plain one.
    #[error("trash item not found: {0}")]
    TrashItemNotFound(uuid::Uuid),
    #[error("reading position does not fit the document format")]
    InvalidPosition,
    /// The font name cannot go into the CSS (spec 02).
    #[error("invalid font name")]
    InvalidFontName,
    #[error("cannot move a directory into itself or a descendant")]
    MoveIntoItself,
    #[error("invalid name: {0}")]
    InvalidName(#[from] crate::workspace::InvalidName),
    #[error("invalid workspace path: {0}")]
    InvalidPath(#[from] crate::paths::InvalidRelativePath),
    #[error("database was opened by a newer Folio: {0}")]
    NewerDatabase(PathBuf),
    #[error("database error on {path}: {source}")]
    Database {
        path: PathBuf,
        #[source]
        source: rusqlite::Error,
    },
    #[error("I/O error on {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    /// An image above the pixel limit (spec 13); `max_megapixels` is that
    /// limit.
    #[error("the image is larger than {max_megapixels} megapixels")]
    ImageTooLarge { max_megapixels: u32 },
    /// A sheet above the cell limit (spec 12); `max_cells` is that limit.
    #[error("the sheet has more than {max_cells} cells")]
    SheetTooLarge { max_cells: u32 },
    /// A document protected in a way Folio does not open yet (spec 12: the
    /// password of an ODS).
    #[error("document {0} is protected in a way Folio does not open")]
    UnsupportedProtection(uuid::Uuid),
    /// A book locked by DRM (spec 14), which Folio cannot open.
    #[error("document {0} is locked by DRM")]
    DrmProtected(uuid::Uuid),
    /// The file of a table changed while it was open (spec 12).
    #[error("document {0} changed while it was open")]
    DocumentChanged(uuid::Uuid),
}

impl Error {
    /// Wraps a system I/O error with the path it happened on.
    pub fn io(path: &Path, source: impl Into<io::Error>) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            source: source.into(),
        }
    }

    /// Wraps a SQLite error with the database file it happened on.
    pub fn database(path: &Path, source: rusqlite::Error) -> Self {
        Self::Database {
            path: path.to_path_buf(),
            source,
        }
    }

    /// A reader failure on the workspace document `id`. The technical reason
    /// only goes to the log.
    pub fn read(id: uuid::Uuid, error: ReadError) -> Self {
        match error {
            ReadError::Cancelled => Self::ConversionCancelled(id),
            error => Self::read_document(id.into(), error),
        }
    }

    /// A reader failure on `doc`, outside a conversion: nothing cancels it.
    pub fn read_document(doc: DocumentRef, error: ReadError) -> Self {
        match error {
            ReadError::PasswordRequired => Self::PasswordRequired(doc),
            ReadError::WrongPassword => Self::WrongPassword(doc),
            ReadError::Cancelled | ReadError::Failed(_) => {
                log::warn!("cannot read document {doc}: {error}");
                Self::ReadFailed(doc)
            }
        }
    }

    /// A writer failure while converting the document `id`. The technical
    /// reason only goes to the log.
    pub fn write(id: uuid::Uuid, reason: &str) -> Self {
        log::warn!("cannot convert document {id}: {reason}");
        Self::WriteFailed(id)
    }

    /// True when a rename failed because source and destination are on
    /// different filesystems (`EXDEV`).
    pub fn crosses_devices(&self) -> bool {
        matches!(self, Self::Io { source, .. } if source.kind() == io::ErrorKind::CrossesDevices)
    }

    /// Whether it is the disk refusing to read or write `file`.
    pub(crate) fn is_io_on(&self, file: &Path) -> bool {
        matches!(self, Self::Io { path, .. } if path == file)
    }

    /// True for an I/O error on something the user is not allowed to reach.
    pub fn is_permission_denied(&self) -> bool {
        matches!(self, Self::Io { source, .. } if source.kind() == io::ErrorKind::PermissionDenied)
    }

    /// True for an I/O error on a path that no longer leads anywhere: it is
    /// not there, or a folder on the way became a file.
    pub fn is_gone_from_disk(&self) -> bool {
        matches!(self, Self::Io { source, .. } if says_gone(source))
    }
}

pub type Result<T> = std::result::Result<T, Error>;
/// Whether `error` says that nothing is at the path anymore.
pub(crate) fn says_gone(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}
