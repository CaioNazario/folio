//! A file opened with the Folio from another app, received into the root of
//! the workspace (spec 09, "Abrir com o Folio (Android)").

use std::path::Path;

use crate::documents::Document;
use crate::documents::index::document_format;
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// Copies the file at `source` into the root of the workspace and
    /// returns it as indexed.
    pub fn receive_document(&self, source: &Path) -> Result<Document> {
        let name = source.file_name().unwrap_or_default();
        if document_format(name).is_none() {
            return Err(Error::NotADocument(source.to_path_buf()));
        }
        // Same test as the import: a file of the workspace stays where it is.
        if RelativePath::from_absolute(self.root(), source).is_ok() {
            return self.index_arrived(source);
        }
        let copied = self.copy_in(source, name, self.root())?;
        self.index_arrived(&copied)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use crate::Error;
    use crate::documents::Format;
    use crate::integrity::test_support::write_file;
    use crate::paths::RelativePath;
    use crate::workspace::Workspace;
    use crate::workspace::test_env::TestEnv;

    /// A workspace, and `Aula.csv` in a folder outside it.
    struct Setup {
        env: TestEnv,
        workspace: Workspace,
        source: PathBuf,
    }

    fn setup() -> Setup {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let source = write_file(&env.dir("Origin"), "Aula.csv", "a,b");
        Setup {
            env,
            workspace,
            source,
        }
    }

    impl Setup {
        fn root_file(&self, name: &str) -> PathBuf {
            self.workspace.root().join(name)
        }
    }

    #[test]
    fn receive_copies_the_file_into_the_workspace_root() {
        let s = setup();

        s.workspace.receive_document(&s.source).unwrap();

        assert_eq!(fs::read_to_string(s.root_file("Aula.csv")).unwrap(), "a,b");
    }

    #[test]
    fn receive_returns_the_indexed_document_of_the_copy() {
        let s = setup();

        let received = s.workspace.receive_document(&s.source).unwrap();

        assert_eq!(received.path, RelativePath::from_bytes("Aula.csv").unwrap());
        assert_eq!(received.format, Format::Csv);
        assert_eq!(
            s.workspace.document(received.id).unwrap().path,
            received.path
        );
    }

    #[test]
    fn receive_leaves_the_source_intact() {
        let s = setup();

        s.workspace.receive_document(&s.source).unwrap();

        assert_eq!(fs::read_to_string(&s.source).unwrap(), "a,b");
    }

    #[test]
    fn receive_adds_a_suffix_when_the_root_already_has_that_name() {
        let s = setup();
        write_file(s.workspace.root(), "Aula.csv", "old");

        let received = s.workspace.receive_document(&s.source).unwrap();

        assert_eq!(received.name, "Aula (1).csv");
        assert_eq!(fs::read_to_string(s.root_file("Aula.csv")).unwrap(), "old");
    }

    #[test]
    fn receive_refuses_a_file_that_is_not_a_document() {
        let s = setup();
        let source = write_file(&s.env.dir("Origin"), "Setup.exe", "MZ");

        let result = s.workspace.receive_document(&source);

        assert!(matches!(result, Err(Error::NotADocument(path)) if path == source));
        assert!(!s.root_file("Setup.exe").exists());
    }

    #[test]
    fn receive_opens_a_file_already_in_the_workspace_without_copying() {
        let s = setup();
        let inside = write_file(s.workspace.root(), "Aula.csv", "a,b");
        let path = RelativePath::from_bytes("Aula.csv").unwrap();
        let indexed = s.workspace.index_file(&path).unwrap().unwrap();

        let received = s.workspace.receive_document(&inside).unwrap();

        assert_eq!(received.id, indexed.id);
        assert!(!s.root_file("Aula (1).csv").exists());
    }

    #[test]
    fn receive_does_not_change_the_last_destination() {
        let s = setup();

        s.workspace.receive_document(&s.source).unwrap();

        assert_eq!(s.workspace.last_destination().unwrap(), None);
    }
}
