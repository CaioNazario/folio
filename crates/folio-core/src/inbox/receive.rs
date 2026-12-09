//! A file opened with the Folio from another app, received into the inbox
//! (spec 09, "Abrir com o Folio (Android)").

use std::path::Path;

use super::InboxDocument;
use super::list::inbox_document;
use crate::documents::index::document_format;
use crate::integrity::publish_copy;
use crate::{Error, Result};

/// Copies the file at `source` into the inbox folder `inbox`, creating it if
/// needed, under its own name (` (n)` on collision, guarantee 2), and returns
/// it as an inbox document. A file of none of the four formats is refused
/// before anything is copied. The source is never touched.
pub fn receive_into_inbox(source: &Path, inbox: &Path) -> Result<InboxDocument> {
    let name = source.file_name().unwrap_or_default();
    if document_format(name).is_none() {
        return Err(Error::NotADocument(source.to_path_buf()));
    }
    std::fs::create_dir_all(inbox).map_err(|e| Error::io(inbox, e))?;
    let copy = publish_copy(source, inbox, name)?;
    let copy_name = copy.file_name().unwrap_or_default();
    inbox_document(&copy, copy_name)?.ok_or_else(|| Error::InboxDocumentNotFound(copy.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::test_support::write_file;

    #[test]
    fn receive_copies_the_file_into_the_inbox_under_its_name() {
        let origin = tempfile::tempdir().unwrap();
        let inbox = tempfile::tempdir().unwrap();
        let source = write_file(origin.path(), "Aula.txt", "conteúdo");

        receive_into_inbox(&source, inbox.path()).unwrap();

        let copy = std::fs::read_to_string(inbox.path().join("Aula.txt")).unwrap();
        assert_eq!(copy, "conteúdo");
    }

    #[test]
    fn receive_returns_the_inbox_entry_of_the_copy() {
        let origin = tempfile::tempdir().unwrap();
        let inbox = tempfile::tempdir().unwrap();
        let source = write_file(origin.path(), "Aula.txt", "conteúdo");

        let received = receive_into_inbox(&source, inbox.path()).unwrap();

        assert_eq!(received.file_name, b"Aula.txt");
        assert_eq!(received.format, crate::documents::Format::Txt);
        assert_eq!(received.size, "conteúdo".len() as u64);
    }

    #[test]
    fn receive_adds_a_suffix_when_the_inbox_already_has_that_name() {
        let origin = tempfile::tempdir().unwrap();
        let inbox = tempfile::tempdir().unwrap();
        write_file(inbox.path(), "Aula.txt", "antigo");
        let source = write_file(origin.path(), "Aula.txt", "novo");

        let received = receive_into_inbox(&source, inbox.path()).unwrap();

        assert_eq!(received.name, "Aula (1).txt");
        assert_eq!(
            std::fs::read_to_string(inbox.path().join("Aula.txt")).unwrap(),
            "antigo"
        );
    }

    #[test]
    fn receive_creates_the_inbox_folder_when_it_does_not_exist() {
        let origin = tempfile::tempdir().unwrap();
        let base = tempfile::tempdir().unwrap();
        let inbox = base.path().join("Download");
        let source = write_file(origin.path(), "Aula.txt", "conteúdo");

        receive_into_inbox(&source, &inbox).unwrap();

        assert!(inbox.join("Aula.txt").is_file());
    }

    #[test]
    fn receive_leaves_the_source_file_untouched() {
        let origin = tempfile::tempdir().unwrap();
        let inbox = tempfile::tempdir().unwrap();
        let source = write_file(origin.path(), "Aula.txt", "conteúdo");

        receive_into_inbox(&source, inbox.path()).unwrap();

        assert_eq!(std::fs::read_to_string(&source).unwrap(), "conteúdo");
    }

    #[test]
    fn receive_refuses_a_file_that_is_not_a_document() {
        let origin = tempfile::tempdir().unwrap();
        let inbox = tempfile::tempdir().unwrap();
        let source = write_file(origin.path(), "planilha.xlsx", "dados");

        let result = receive_into_inbox(&source, inbox.path());

        assert!(matches!(result, Err(Error::NotADocument(path)) if path == source));
        assert_eq!(std::fs::read_dir(inbox.path()).unwrap().count(), 0);
    }
}
