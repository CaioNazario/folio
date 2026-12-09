//! Where a document or a directory is on disk, so the system can show it in
//! the file manager, copy it or drag it to another app (spec 10). The path
//! never crosses the bridge: `src-tauri` hands it straight to the plugin.

use std::fs;
use std::path::PathBuf;

use uuid::Uuid;

use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// The absolute path of the document `id`: of the link itself for a
    /// symlink (spec 04).
    pub fn document_file(&self, id: Uuid) -> Result<PathBuf> {
        Ok(self.document_on_disk(id)?.path.resolve(self.root()))
    }

    /// The absolute path of the project or folder at `path`, as long as it
    /// is still on disk.
    pub fn dir_file(&self, path: &RelativePath) -> Result<PathBuf> {
        let full = path.resolve(self.root());
        fs::symlink_metadata(&full).map_err(|e| Error::io(&full, e))?;
        Ok(full)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use uuid::Uuid;

    use crate::Error;
    use crate::documents::test_docs::write_doc;
    use crate::paths::RelativePath;
    use crate::workspace::Workspace;
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &RelativePath) -> Uuid {
        workspace.index_file(path).unwrap().unwrap().id
    }

    #[test]
    fn document_file_returns_absolute_path_of_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(
            &workspace,
            &write_doc(&workspace, "Faculdade/TCC.pdf", b"%PDF-1.7\n"),
        );

        let file = workspace.document_file(id).unwrap();

        assert_eq!(file, workspace.root().join("Faculdade/TCC.pdf"));
    }

    #[test]
    fn document_file_of_symlink_returns_the_link_not_its_target() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let outside = tempfile::tempdir().unwrap();
        let real = outside.path().join("Contrato.pdf");
        fs::write(&real, b"%PDF-1.7\n").unwrap();
        symlink(&real, workspace.root().join("Contrato.pdf")).unwrap();
        let id = indexed(
            &workspace,
            &RelativePath::from_bytes("Contrato.pdf").unwrap(),
        );

        let file = workspace.document_file(id).unwrap();

        assert_eq!(file, workspace.root().join("Contrato.pdf"));
    }

    #[test]
    fn document_file_fails_with_document_not_found_when_file_is_gone() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, &write_doc(&workspace, "Sumiu.txt", b"texto\n"));
        fs::remove_file(workspace.root().join("Sumiu.txt")).unwrap();

        let result = workspace.document_file(id);

        assert!(matches!(result, Err(Error::DocumentNotFound(gone)) if gone == id));
    }

    #[test]
    fn dir_file_returns_absolute_path_of_folder() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let project = workspace.create_project("Faculdade").unwrap();
        let folder = workspace.create_folder(&project, "TCC").unwrap();

        let file = workspace.dir_file(&folder).unwrap();

        assert_eq!(file, workspace.root().join("Faculdade/TCC"));
    }

    #[test]
    fn dir_file_fails_with_io_error_when_folder_is_gone() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let project = workspace.create_project("Sumiu").unwrap();
        fs::remove_dir(workspace.root().join("Sumiu")).unwrap();

        let result = workspace.dir_file(&project);

        let gone = workspace.root().join("Sumiu");
        assert!(matches!(result, Err(Error::Io { path, .. }) if path == gone));
    }
}
