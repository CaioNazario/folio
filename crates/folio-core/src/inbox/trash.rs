//! "Mover para lixeira" of a file of the inbox (spec 09, "Ações"): to the
//! system trash, never deleted for good (spec 01, guarantee 4).

use std::path::Path;

use super::move_in::inbox_file;
use crate::Result;
use crate::integrity::{Trash, delete_to_trash};

/// Sends the file `file_name` of the inbox folder `inbox` to `trash`.
pub fn trash_from_inbox(trash: &dyn Trash, inbox: &Path, file_name: &[u8]) -> Result<()> {
    delete_to_trash(trash, &inbox_file(inbox, file_name)?)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::Error;
    use crate::testing::{BrokenTrash, RecordingTrash};
    use crate::workspace::InvalidName;

    #[test]
    fn trash_from_inbox_sends_file_to_trash() {
        let inbox = tempfile::tempdir().unwrap();
        let file = inbox.path().join("Edital.pdf");
        fs::write(&file, "edital").unwrap();
        let trash = RecordingTrash::default();

        trash_from_inbox(&trash, inbox.path(), b"Edital.pdf").unwrap();

        assert_eq!(trash.sent(), [file]);
    }

    #[test]
    fn trash_from_inbox_fails_with_inbox_document_not_found_when_file_is_gone() {
        let inbox = tempfile::tempdir().unwrap();
        let trash = RecordingTrash::default();

        let result = trash_from_inbox(&trash, inbox.path(), b"Edital.pdf");

        let gone = inbox.path().join("Edital.pdf");
        assert!(matches!(result, Err(Error::InboxDocumentNotFound(path)) if path == gone));
        assert!(trash.sent().is_empty());
    }

    #[test]
    fn trash_from_inbox_refuses_name_reaching_outside_inbox() {
        let home = tempfile::tempdir().unwrap();
        let inbox = home.path().join("Downloads");
        fs::create_dir(&inbox).unwrap();
        fs::write(home.path().join("segredo.txt"), "segredo").unwrap();
        let trash = RecordingTrash::default();

        let result = trash_from_inbox(&trash, &inbox, b"../segredo.txt");

        assert!(matches!(
            result,
            Err(Error::InvalidName(InvalidName::ContainsSlash))
        ));
        assert!(trash.sent().is_empty());
    }

    #[test]
    fn trash_from_inbox_keeps_file_when_trash_is_unavailable() {
        let inbox = tempfile::tempdir().unwrap();
        let file = inbox.path().join("Edital.pdf");
        fs::write(&file, "edital").unwrap();

        let result = trash_from_inbox(&BrokenTrash, inbox.path(), b"Edital.pdf");

        assert!(matches!(result, Err(Error::TrashUnavailable { path, .. }) if path == file));
        assert_eq!(fs::read_to_string(&file).unwrap(), "edital");
    }
}
