//! Mapping of the core errors onto [`BridgeError`], by the data each one
//! carries.

use std::path::Path;

use super::BridgeError;
use crate::Error;

impl From<&Error> for BridgeError {
    fn from(error: &Error) -> Self {
        path_only(error)
            .or_else(|| state_only(error))
            .or_else(|| document_only(error))
            .or_else(|| conversion(error))
            .or_else(|| kind_only(error))
            .or_else(|| content_limit(error))
            .or_else(|| annotation(error))
            .unwrap_or_else(|| with_other_data(error))
    }
}

/// The errors that carry nothing but a path.
fn path_only(error: &Error) -> Option<BridgeError> {
    let bridged = match error {
        Error::NoAtomicSupport(path) => BridgeError::NoAtomicSupport { path: text(path) },
        Error::CopyMismatch(path) => BridgeError::CopyMismatch { path: text(path) },
        Error::WorkspaceNotFound(path) => BridgeError::WorkspaceNotFound { path: text(path) },
        Error::InboxNotFound(path) => BridgeError::InboxNotFound { path: text(path) },
        Error::ForbiddenRoot(path) => BridgeError::ForbiddenRoot { path: text(path) },
        Error::WorldWritableRoot(path) => BridgeError::WorldWritableRoot { path: text(path) },
        Error::NestedWorkspace { ancestor } => BridgeError::NestedWorkspace {
            path: text(ancestor),
        },
        Error::PermissionDenied(path) => BridgeError::PermissionDenied { path: text(path) },
        Error::RelativeSymlink(path) => BridgeError::RelativeSymlink {
            path: path.display(),
        },
        Error::Io { path, .. } => BridgeError::Io { path: text(path) },
        _ => return None,
    };
    Some(bridged)
}

/// The errors about the state a workspace keeps, with nothing but a path.
fn state_only(error: &Error) -> Option<BridgeError> {
    let bridged = match error {
        Error::UnsafeStateDir(path) => BridgeError::UnsafeStateDir { path: text(path) },
        Error::NewerDatabase(path) => BridgeError::NewerDatabase { path: text(path) },
        Error::Database { path, .. } => BridgeError::Database { path: text(path) },
        _ => return None,
    };
    Some(bridged)
}

/// The errors that carry nothing but a document id.
fn document_only(error: &Error) -> Option<BridgeError> {
    let bridged = match error {
        Error::DocumentNotFound(id) => BridgeError::DocumentNotFound { id: id.to_string() },
        Error::InvalidDocument(id) => BridgeError::InvalidDocument { id: id.to_string() },
        Error::ReadFailed(id) => BridgeError::ReadFailed { id: id.to_string() },
        Error::DocumentChanged(id) => BridgeError::DocumentChanged { id: id.to_string() },
        Error::UnsupportedProtection(id) => {
            BridgeError::UnsupportedProtection { id: id.to_string() }
        }
        Error::DrmProtected(id) => BridgeError::DrmProtected { id: id.to_string() },
        Error::PasswordRequired(id) => BridgeError::PasswordRequired { id: id.to_string() },
        Error::WrongPassword(id) => BridgeError::WrongPassword { id: id.to_string() },
        Error::TrashItemNotFound(id) => BridgeError::TrashItemNotFound { id: id.to_string() },
        _ => return None,
    };
    Some(bridged)
}

/// The errors of a conversion (spec 08).
fn conversion(error: &Error) -> Option<BridgeError> {
    let bridged = match error {
        Error::WriteFailed(id) => BridgeError::WriteFailed { id: id.to_string() },
        Error::ConversionCancelled(id) => BridgeError::ConversionCancelled { id: id.to_string() },
        Error::ConversionUnavailable(id, target) => BridgeError::ConversionUnavailable {
            id: id.to_string(),
            target: *target,
        },
        _ => return None,
    };
    Some(bridged)
}

/// The errors that carry nothing but their kind.
fn kind_only(error: &Error) -> Option<BridgeError> {
    let bridged = match error {
        Error::NoWorkspaceOpen => BridgeError::NoWorkspaceOpen,
        Error::ClipboardUnavailable(_) => BridgeError::ClipboardUnavailable,
        Error::WorkspaceInUse => BridgeError::WorkspaceInUse,
        Error::StorageAccessDenied => BridgeError::StorageAccessDenied,
        Error::InvalidPosition => BridgeError::InvalidPosition,
        Error::MoveIntoItself => BridgeError::MoveIntoItself,
        Error::Unreadable => BridgeError::Unreadable,
        Error::OutsideWorkspace => BridgeError::OutsideWorkspace,
        Error::InvalidFontName => BridgeError::InvalidFontName,
        Error::PathNotChosen(_) => BridgeError::PathNotChosen,
        _ => return None,
    };
    Some(bridged)
}

/// The errors of content above a limit: an image's pixels (spec 13), a
/// sheet's cells (spec 12).
fn content_limit(error: &Error) -> Option<BridgeError> {
    match error {
        Error::ImageTooLarge { max_megapixels } => Some(BridgeError::ImageTooLarge {
            max_megapixels: *max_megapixels,
        }),
        Error::SheetTooLarge { max_cells } => Some(BridgeError::SheetTooLarge {
            max_cells: *max_cells,
        }),
        _ => None,
    }
}

/// The errors of annotations.
fn annotation(error: &Error) -> Option<BridgeError> {
    let bridged = match error {
        Error::AnnotationsUnsupported(id) => {
            BridgeError::AnnotationsUnsupported { id: id.to_string() }
        }
        Error::AnnotationNotFound(id) => BridgeError::AnnotationNotFound { id: id.to_string() },
        Error::InvalidAnnotationRange => BridgeError::InvalidAnnotationRange,
        Error::InvalidQuote { max } => BridgeError::InvalidQuote { max: *max },
        Error::NoteTooLong { max } => BridgeError::NoteTooLong { max: *max },
        _ => return None,
    };
    Some(bridged)
}

fn with_other_data(error: &Error) -> BridgeError {
    match error {
        Error::AlreadyExists(path) => BridgeError::AlreadyExists {
            path: text(path),
            name: file_name(path),
        },
        Error::InboxDocumentNotFound(path) => BridgeError::InboxDocumentNotFound {
            name: file_name(path),
        },
        Error::NotADocument(path) => BridgeError::NotADocument {
            name: file_name(path),
        },
        Error::InvalidName(reason) => BridgeError::InvalidName {
            reason: reason.clone(),
        },
        Error::InvalidPath(reason) => BridgeError::InvalidPath {
            reason: reason.clone(),
        },
        Error::TooLarge { limit } => BridgeError::TooLarge { limit: *limit },
        _ => unreachable!("other errors are bridged by the functions above"),
    }
}

fn text(path: &Path) -> String {
    path.display().to_string()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
