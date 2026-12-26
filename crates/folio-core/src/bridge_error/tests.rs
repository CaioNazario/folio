//! Tests of the mapping onto [`BridgeError`].

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::BridgeError;
use crate::Error;

fn bridged(error: Error) -> Value {
    serde_json::to_value(BridgeError::from(&error)).unwrap()
}

#[test]
fn bridge_error_serializes_with_kind_tag_and_named_fields() {
    let error = Error::AlreadyExists(PathBuf::from("/home/ana/Folio/Trabalho.docx"));

    assert_eq!(
        bridged(error),
        json!({
            "kind": "AlreadyExists",
            "path": "/home/ana/Folio/Trabalho.docx",
            "name": "Trabalho.docx",
        })
    );
}

#[test]
fn bridges_too_large() {
    let error = Error::TooLarge { limit: 1024 };

    assert_eq!(bridged(error), json!({ "kind": "TooLarge", "limit": 1024 }));
}

#[test]
fn bridges_image_too_large_with_max_megapixels() {
    let error = Error::ImageTooLarge {
        max_megapixels: 100,
    };

    assert_eq!(
        bridged(error),
        json!({ "kind": "ImageTooLarge", "maxMegapixels": 100 })
    );
}

#[test]
fn bridges_trash_item_not_found_with_its_id() {
    let id = uuid::Uuid::nil();

    let bridged = bridged(Error::TrashItemNotFound(id));

    let expected = json!({ "kind": "TrashItemNotFound", "id": id.to_string() });
    assert_eq!(bridged, expected);
}

#[test]
fn bridge_error_of_unit_variant_has_only_kind() {
    let bridged = [
        Error::WorkspaceInUse,
        Error::MoveIntoItself,
        Error::InvalidPosition,
        Error::InvalidFontName,
    ]
    .map(bridged);

    assert_eq!(
        bridged,
        [
            json!({ "kind": "WorkspaceInUse" }),
            json!({ "kind": "MoveIntoItself" }),
            json!({ "kind": "InvalidPosition" }),
            json!({ "kind": "InvalidFontName" }),
        ]
    );
}

#[test]
fn bridge_error_of_io_error_keeps_only_path() {
    let source = std::io::Error::other("disk on fire");
    let error = Error::io(Path::new("/home/ana/Folio/Nota.txt"), source);

    assert_eq!(
        bridged(error),
        json!({ "kind": "Io", "path": "/home/ana/Folio/Nota.txt" })
    );
}

#[test]
fn bridge_error_of_database_error_keeps_only_path() {
    let source = rusqlite::Error::InvalidQuery;
    let error = Error::database(Path::new("/home/ana/Folio/.folio/folio.db"), source);

    assert_eq!(
        bridged(error),
        json!({ "kind": "Database", "path": "/home/ana/Folio/.folio/folio.db" })
    );
}

#[test]
fn bridge_error_carries_document_id() {
    let id = uuid::Uuid::from_u128(7);

    let bridged = [
        Error::DocumentNotFound(id),
        Error::InvalidDocument(id.into()),
    ]
    .map(bridged);

    let id = "00000000-0000-0000-0000-000000000007";
    assert_eq!(
        bridged,
        [
            json!({ "kind": "DocumentNotFound", "id": id }),
            json!({ "kind": "InvalidDocument", "id": id }),
        ]
    );
}

#[test]
fn bridge_error_of_read_failed_carries_document_id() {
    let id = uuid::Uuid::from_u128(7);

    assert_eq!(
        bridged(Error::ReadFailed(id.into())),
        json!({ "kind": "ReadFailed", "id": "00000000-0000-0000-0000-000000000007" })
    );
}

#[test]
fn bridge_error_of_write_failed_carries_document_id() {
    let id = uuid::Uuid::from_u128(7);

    assert_eq!(
        bridged(Error::WriteFailed(id)),
        json!({ "kind": "WriteFailed", "id": "00000000-0000-0000-0000-000000000007" })
    );
}

#[test]
fn bridge_error_of_conversion_cancelled_carries_document_id() {
    let id = uuid::Uuid::from_u128(7);

    assert_eq!(
        bridged(Error::ConversionCancelled(id)),
        json!({ "kind": "ConversionCancelled", "id": "00000000-0000-0000-0000-000000000007" })
    );
}

#[test]
fn bridge_error_of_conversion_unavailable_carries_id_and_target() {
    let id = uuid::Uuid::from_u128(7);
    let error = Error::ConversionUnavailable(id, crate::documents::Format::Docx);

    assert_eq!(
        bridged(error),
        json!({
            "kind": "ConversionUnavailable",
            "id": "00000000-0000-0000-0000-000000000007",
            "target": "docx",
        })
    );
}

#[test]
fn bridge_error_of_inbox_document_carries_its_file_name() {
    let doc = crate::DocumentRef::Inbox("/home/ana/Downloads/Edital.pdf".into());

    assert_eq!(
        bridged(Error::PasswordRequired(doc)),
        json!({ "kind": "PasswordRequired", "id": "Edital.pdf" })
    );
}

#[test]
fn bridge_error_of_password_errors_carries_document_id() {
    let id = uuid::Uuid::from_u128(7);

    let bridged = [
        Error::PasswordRequired(id.into()),
        Error::WrongPassword(id.into()),
    ]
    .map(bridged);

    let id = "00000000-0000-0000-0000-000000000007";
    assert_eq!(
        bridged,
        [
            json!({ "kind": "PasswordRequired", "id": id }),
            json!({ "kind": "WrongPassword", "id": id }),
        ]
    );
}

#[test]
fn bridge_error_flattens_invalid_name_reason() {
    let error = Error::InvalidName(crate::workspace::InvalidName::Hidden);

    assert_eq!(
        bridged(error),
        json!({ "kind": "InvalidName", "reason": "Hidden" })
    );
}

#[test]
fn bridge_error_flattens_invalid_path_reason() {
    let error = Error::InvalidPath(crate::paths::InvalidRelativePath::OutsideRoot);

    assert_eq!(
        bridged(error),
        json!({ "kind": "InvalidPath", "reason": "OutsideRoot" })
    );
}

/// Errors that carry a path, each with the `kind` it bridges to.
fn path_errors() -> [(Error, &'static str); 9] {
    let path = || PathBuf::from("/home/ana/Folio");
    let relative = crate::paths::RelativePath::from_bytes("Folio/atalho").unwrap();
    [
        (Error::NoAtomicSupport(path()), "NoAtomicSupport"),
        (Error::CopyMismatch(path()), "CopyMismatch"),
        (Error::WorkspaceNotFound(path()), "WorkspaceNotFound"),
        (Error::InboxNotFound(path()), "InboxNotFound"),
        (Error::ForbiddenRoot(path()), "ForbiddenRoot"),
        (
            Error::NestedWorkspace { ancestor: path() },
            "NestedWorkspace",
        ),
        (Error::PermissionDenied(path()), "PermissionDenied"),
        (Error::RelativeSymlink(relative), "RelativeSymlink"),
        (Error::NewerDatabase(path()), "NewerDatabase"),
    ]
}

#[test]
fn bridge_error_of_other_path_errors_carries_path() {
    for (error, kind) in path_errors() {
        let path = match &error {
            Error::RelativeSymlink(_) => "Folio/atalho",
            _ => "/home/ana/Folio",
        };

        assert_eq!(bridged(error), json!({ "kind": kind, "path": path }));
    }
}

#[test]
fn bridges_unsafe_state_dir_with_its_path() {
    let error = Error::UnsafeStateDir(PathBuf::from("/home/ana/Folio/.folio"));

    assert_eq!(
        bridged(error),
        json!({ "kind": "UnsafeStateDir", "path": "/home/ana/Folio/.folio" })
    );
}

#[test]
fn bridges_outside_workspace_as_its_kind() {
    assert_eq!(
        bridged(Error::OutsideWorkspace),
        json!({ "kind": "OutsideWorkspace" })
    );
}

#[test]
fn bridges_world_writable_root_with_its_path() {
    let error = Error::WorldWritableRoot(PathBuf::from("/tmp"));

    assert_eq!(
        bridged(error),
        json!({ "kind": "WorldWritableRoot", "path": "/tmp" })
    );
}

#[test]
fn bridges_path_not_chosen_as_its_kind_without_the_path() {
    let error = Error::PathNotChosen(PathBuf::from("/home/ana/.ssh"));

    assert_eq!(bridged(error), json!({ "kind": "PathNotChosen" }));
}

#[test]
fn bridge_error_of_clipboard_unavailable_has_only_its_kind() {
    let error = Error::ClipboardUnavailable("no data-control protocol".into());

    assert_eq!(bridged(error), json!({ "kind": "ClipboardUnavailable" }));
}

#[test]
fn bridge_error_of_storage_access_denied_has_only_its_kind() {
    assert_eq!(
        bridged(Error::StorageAccessDenied),
        json!({ "kind": "StorageAccessDenied" })
    );
}

#[test]
fn bridges_unreadable_as_its_kind() {
    assert_eq!(bridged(Error::Unreadable), json!({ "kind": "Unreadable" }));
}

#[test]
fn bridge_error_of_no_workspace_open_has_only_kind() {
    assert_eq!(
        bridged(Error::NoWorkspaceOpen),
        json!({ "kind": "NoWorkspaceOpen" })
    );
}

#[test]
fn bridge_error_of_document_changed_carries_document_id() {
    let id = uuid::Uuid::from_u128(7);

    assert_eq!(
        bridged(Error::DocumentChanged(id)),
        json!({ "kind": "DocumentChanged", "id": "00000000-0000-0000-0000-000000000007" })
    );
}

#[test]
fn bridges_sheet_too_large_with_max_cells() {
    let error = Error::SheetTooLarge {
        max_cells: 5_000_000,
    };

    assert_eq!(
        bridged(error),
        json!({ "kind": "SheetTooLarge", "maxCells": 5_000_000 })
    );
}

#[test]
fn bridges_unsupported_protection_with_the_document() {
    let id = uuid::Uuid::from_u128(7);

    assert_eq!(
        bridged(Error::UnsupportedProtection(id)),
        json!({ "kind": "UnsupportedProtection", "id": "00000000-0000-0000-0000-000000000007" })
    );
}

#[test]
fn bridges_drm_protected_with_the_document() {
    let id = uuid::Uuid::from_u128(7);

    assert_eq!(
        bridged(Error::DrmProtected(id)),
        json!({ "kind": "DrmProtected", "id": "00000000-0000-0000-0000-000000000007" })
    );
}
