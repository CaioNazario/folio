//! "Mover para lixeira" of a file of the inbox (spec 09, "Ações"): to the
//! Folio trash of the open workspace, never deleted for good (spec 01,
//! guarantee 4; spec 11).

use std::path::Path;

use super::move_in::inbox_file;
use crate::Result;
use crate::folio_trash::{Entry, TrashKind, TrashOrigin};
use crate::workspace::Workspace;

impl Workspace {
    /// Sends the file `file_name` of the inbox folder `inbox` to the Folio
    /// trash, from where it can be restored to the inbox.
    pub fn trash_inbox_file(&self, inbox: &Path, file_name: &[u8]) -> Result<()> {
        let file = inbox_file(inbox, file_name)?;
        let entry = Entry {
            kind: TrashKind::Document,
            origin: TrashOrigin::Inbox,
            original: None,
        };
        self.send_to_trash(&file, entry).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::Error;
    use crate::workspace::InvalidName;
    use crate::workspace::test_env::TestEnv;

    #[test]
    fn trash_inbox_file_moves_it_into_folio_trash() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Edital.pdf"), "edital").unwrap();

        workspace.trash_inbox_file(&inbox, b"Edital.pdf").unwrap();

        let (id, original, origin): (String, Option<Vec<u8>>, String) = workspace
            .conn()
            .query_row("SELECT id, original_path, origin FROM trash", [], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .unwrap();
        let kept = workspace
            .root()
            .join(".folio/trash")
            .join(id)
            .join("Edital.pdf");
        assert_eq!(fs::read_to_string(kept).unwrap(), "edital");
        assert!(!inbox.join("Edital.pdf").exists());
        assert_eq!((original, origin), (None, "inbox".to_string()));
    }

    #[test]
    fn trash_inbox_file_fails_with_inbox_document_not_found_when_file_is_gone() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let inbox = env.dir("Downloads");

        let result = workspace.trash_inbox_file(&inbox, b"Edital.pdf");

        let gone = inbox.join("Edital.pdf");
        assert!(matches!(result, Err(Error::InboxDocumentNotFound(path)) if path == gone));
    }

    #[test]
    fn trash_inbox_file_refuses_name_reaching_outside_inbox() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let inbox = env.dir("Downloads");
        fs::write(env.home().join("segredo.txt"), "segredo").unwrap();

        let result = workspace.trash_inbox_file(&inbox, b"../segredo.txt");

        assert!(matches!(
            result,
            Err(Error::InvalidName(InvalidName::ContainsSlash))
        ));
        assert!(env.home().join("segredo.txt").exists());
    }

    #[test]
    fn trash_inbox_file_keeps_file_when_the_trash_cannot_be_made() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Edital.pdf"), "edital").unwrap();
        // A plain file where the trash folder must go.
        fs::write(workspace.root().join(".folio/trash"), "bloqueio").unwrap();

        let result = workspace.trash_inbox_file(&inbox, b"Edital.pdf");

        assert!(matches!(result, Err(Error::Io { .. })));
        assert_eq!(
            fs::read_to_string(inbox.join("Edital.pdf")).unwrap(),
            "edital"
        );
    }
}
