//! Operations on documents, by id (spec 04). All follow spec 01: disk first,
//! never overwriting.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use rusqlite::Connection;
use uuid::Uuid;

use super::Document;
use super::index::{document_format, mark_missing};
use crate::db::rebase::set_missing_aside;
use crate::folio_trash::{Entry, TrashKind, TrashOrigin};
use crate::integrity::{move_with_suffix, rename_no_replace};
use crate::paths::RelativePath;
use crate::workspace::connection::ConnectionGuard;
use crate::workspace::ops::entry_path;
use crate::workspace::{InvalidName, Workspace, validate_name};
use crate::{Error, Result};

impl Workspace {
    /// Renames the document to `new_stem`, keeping its extension so a rename
    /// never changes the format.
    pub fn rename_document(&self, id: Uuid, new_stem: &str) -> Result<Document> {
        // Held from the read to the update, like `relocate`: a scan in between
        // would take the old path for gone.
        let conn = self.conn();
        let doc = self.on_disk(self.select_document(&conn, id)?)?;
        let new_name = renamed_file_name(new_stem, &doc.path)?;
        self.checked_dir(doc.path.parent().as_ref())?;
        let new_path = entry_path(doc.path.parent().as_ref(), &new_name)?;
        #[cfg(test)]
        before_disk::run();
        rename_no_replace(
            &doc.path.resolve(self.root()),
            &new_path.resolve(self.root()),
        )?;
        self.follow_path(conn, id, &new_path)
    }

    /// Moves the document into `parent` (the root for `None`), adding
    /// ` (n)` when the name is taken there (spec 01).
    pub fn move_document(&self, id: Uuid, parent: Option<&RelativePath>) -> Result<Document> {
        let conn = self.conn();
        let doc = self.on_disk(self.select_document(&conn, id)?)?;
        self.ensure_movable(&doc, parent)?;
        self.checked_dir(doc.path.parent().as_ref())?;
        let dest_dir = self.checked_dir(parent)?;
        #[cfg(test)]
        before_disk::run();
        let moved = move_with_suffix(&doc.path.resolve(self.root()), &dest_dir)?;
        let new_path = RelativePath::from_absolute(self.root(), &moved)?;
        self.follow_path(conn, id, &new_path)
    }

    /// [`Workspace::move_document`] for a drag: dropping the document on the
    /// folder it is already in does nothing and gives `None` (spec 10,
    /// "Arrastar para mover").
    pub fn move_document_if_elsewhere(
        &self,
        id: Uuid,
        parent: Option<&RelativePath>,
    ) -> Result<Option<Document>> {
        if self.document(id)?.path.parent().as_ref() == parent {
            return Ok(None);
        }
        self.move_document(id, parent).map(Some)
    }

    /// Sends the document to the Folio trash (spec 11). It leaves the interface and
    /// stays missing in the index, so restoring it brings back its id
    /// (spec 05).
    pub fn trash_document(&self, id: Uuid) -> Result<()> {
        let doc = self.document_on_disk(id)?;
        // A link on the way there may lead out of the workspace.
        self.checked_dir(doc.path.parent().as_ref())?;
        let entry = Entry {
            kind: TrashKind::Document,
            origin: TrashOrigin::Workspace,
            original: Some(&doc.path),
        };
        self.send_to_trash(&doc.path.resolve(self.root()), entry)?;
        let now = self.clock.now_millis();
        self.update_index_after_disk(|conn| mark_missing(conn, id, now));
        Ok(())
    }

    /// The document with `id`, as long as its file (or link) is still on disk.
    pub(crate) fn document_on_disk(&self, id: Uuid) -> Result<Document> {
        self.on_disk(self.document(id)?)
    }

    fn on_disk(&self, doc: Document) -> Result<Document> {
        if fs::symlink_metadata(doc.path.resolve(self.root())).is_err() {
            return Err(Error::DocumentNotFound(doc.id));
        }
        Ok(doc)
    }

    /// Records where the file of `id` went and gives the connection back. It
    /// asks for a metadata pass: one may have looked for the file at the old path.
    fn follow_path(
        &self,
        mut conn: ConnectionGuard<'_>,
        id: Uuid,
        path: &RelativePath,
    ) -> Result<Document> {
        let now = self.clock.now_millis();
        self.log_index_failure(set_path(&mut conn, id, path, now));
        drop(conn);
        self.passes.request();
        self.shown_document(id)
    }

    /// A symlink with a relative target would break in another directory.
    fn ensure_movable(&self, doc: &Document, parent: Option<&RelativePath>) -> Result<()> {
        if doc.path.parent().as_ref() == parent {
            return Ok(());
        }
        let target = fs::read_link(doc.path.resolve(self.root()));
        if target.is_ok_and(|target| target.is_relative()) {
            return Err(Error::RelativeSymlink(doc.path.clone()));
        }
        Ok(())
    }
}

/// The file name of the document at `path` renamed to `new_stem`. It has to
/// stay a document's: the scan would drop any other (`~$Nota.md`).
fn renamed_file_name(new_stem: &str, path: &RelativePath) -> Result<OsString> {
    let name = with_extension_of(&validate_name(new_stem)?, path);
    if document_format(&name).is_none() {
        return Err(InvalidName::Reserved.into());
    }
    Ok(name)
}

/// `stem` plus the extension of `path`, exactly as it is on disk.
fn with_extension_of(stem: &str, path: &RelativePath) -> OsString {
    let mut name = OsString::from(stem);
    if let Some(extension) = Path::new(path.file_name()).extension() {
        name.push(".");
        name.push(extension);
    }
    name
}

/// Paths are unique, and another document may still hold the one the file
/// took: it is set aside first.
fn set_path(
    conn: &mut Connection,
    id: Uuid,
    path: &RelativePath,
    now: i64,
) -> rusqlite::Result<()> {
    let change = conn.savepoint()?;
    set_missing_aside(&change, path, now)?;
    change.execute(
        "UPDATE documents SET path = ?2 WHERE id = ?1",
        (id.to_string(), path),
    )?;
    change.commit()
}

/// Lets a test act between the read of a document and the change of its file,
/// on the thread that runs the operation.
#[cfg(test)]
pub(crate) mod before_disk {
    use std::cell::RefCell;

    type Action = Box<dyn Fn()>;

    thread_local!(static ACTION: RefCell<Option<Action>> = RefCell::default());

    pub fn set(action: impl Fn() + 'static) {
        ACTION.set(Some(Box::new(action)));
    }

    pub fn run() {
        ACTION.with_borrow(|action| action.iter().for_each(|action| action()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::test_docs::write_doc;
    use crate::workspace::InvalidName;
    use crate::workspace::test_env::TestEnv;

    fn rel(text: &str) -> RelativePath {
        RelativePath::from_bytes(text).unwrap()
    }

    /// Writes and indexes a document, returning its id.
    fn indexed(workspace: &Workspace, path: &str) -> Uuid {
        let path = write_doc(workspace, path, b"%PDF-1.7\n");
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn rename_document_keeps_extension_and_id() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Faculdade/Trabalho.PDF");

        let renamed = workspace.rename_document(id, " Trabalho final ").unwrap();

        assert_eq!(
            (renamed.id, renamed.path),
            (id, rel("Faculdade/Trabalho final.PDF"))
        );
        assert!(
            workspace
                .root()
                .join("Faculdade/Trabalho final.PDF")
                .is_file()
        );
    }

    #[test]
    fn rename_document_rejects_invalid_name() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.pdf");

        let result = workspace.rename_document(id, "a/b");

        assert!(matches!(
            result,
            Err(Error::InvalidName(InvalidName::ContainsSlash))
        ));
    }

    #[test]
    fn rename_document_fails_with_already_exists() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.pdf");
        write_doc(&workspace, "Final.pdf", b"outro");

        let result = workspace.rename_document(id, "Final");

        assert!(matches!(result, Err(Error::AlreadyExists(_))));
        assert_eq!(workspace.document(id).unwrap().path, rel("Trabalho.pdf"));
    }

    #[test]
    fn move_document_keeps_id_and_updates_path() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Faculdade/Trabalho.pdf");
        env.dir("Folio/Arquivo");

        let moved = workspace.move_document(id, Some(&rel("Arquivo"))).unwrap();

        assert_eq!((moved.id, moved.path), (id, rel("Arquivo/Trabalho.pdf")));
        assert!(workspace.root().join("Arquivo/Trabalho.pdf").is_file());
    }

    #[test]
    fn move_document_refuses_dest_that_is_a_symlink_outside_workspace() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Faculdade/Trabalho.pdf");
        let outside = env.dir("Outside");
        std::os::unix::fs::symlink(&outside, workspace.root().join("Link")).unwrap();

        let result = workspace.move_document(id, Some(&rel("Link")));

        assert!(matches!(result, Err(Error::OutsideWorkspace)));
        assert!(workspace.root().join("Faculdade/Trabalho.pdf").is_file());
        assert_eq!(std::fs::read_dir(outside).unwrap().count(), 0);
    }

    #[test]
    fn move_document_accepts_dest_inside_workspace_through_symlinked_root() {
        let env = TestEnv::new();
        let real = env.dir("Disk/Folio");
        let linked = env.home().join("Docs");
        std::os::unix::fs::symlink(&real, &linked).unwrap();
        let workspace = Workspace::open(&linked, &env.services).unwrap();
        let id = indexed(&workspace, "Faculdade/Trabalho.pdf");
        env.dir("Disk/Folio/Arquivo");

        let moved = workspace.move_document(id, Some(&rel("Arquivo"))).unwrap();

        assert_eq!(moved.path, rel("Arquivo/Trabalho.pdf"));
        assert!(real.join("Arquivo/Trabalho.pdf").is_file());
    }

    #[test]
    fn rename_document_refuses_parent_that_is_a_symlink_outside_workspace() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let outside = env.dir("Outside");
        std::os::unix::fs::symlink(&outside, workspace.root().join("Link")).unwrap();
        let id = indexed(&workspace, "Link/Trabalho.pdf");

        let result = workspace.rename_document(id, "Novo");

        assert!(matches!(result, Err(Error::OutsideWorkspace)));
        assert!(outside.join("Trabalho.pdf").is_file());
    }

    #[test]
    fn checked_dir_refuses_symlink_into_folio_dir() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Faculdade/Trabalho.pdf");
        let state = workspace.root().join(".folio/tmp");
        std::os::unix::fs::symlink(&state, workspace.root().join("Link")).unwrap();

        let result = workspace.move_document(id, Some(&rel("Link")));

        assert!(matches!(result, Err(Error::OutsideWorkspace)));
        assert!(workspace.root().join("Faculdade/Trabalho.pdf").is_file());
        assert_eq!(std::fs::read_dir(state).unwrap().count(), 0);
    }

    #[test]
    fn move_document_adds_suffix_when_name_taken() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Faculdade/Trabalho.pdf");
        write_doc(&workspace, "Arquivo/Trabalho.pdf", b"o que ja estava");

        let moved = workspace.move_document(id, Some(&rel("Arquivo"))).unwrap();

        assert_eq!(moved.path, rel("Arquivo/Trabalho (1).pdf"));
        let kept = std::fs::read(workspace.root().join("Arquivo/Trabalho.pdf")).unwrap();
        assert_eq!(kept, b"o que ja estava");
    }

    #[test]
    fn move_document_if_elsewhere_does_nothing_when_dropped_on_its_own_folder() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Faculdade/Trabalho.pdf");

        let moved = workspace
            .move_document_if_elsewhere(id, Some(&rel("Faculdade")))
            .unwrap();

        assert_eq!(moved, None);
        assert_eq!(
            workspace.document(id).unwrap().path,
            rel("Faculdade/Trabalho.pdf")
        );
        assert!(!workspace.root().join("Faculdade/Trabalho (1).pdf").exists());
    }

    /// A symlink at `link` (inside the workspace) pointing to `target`, indexed.
    fn indexed_link(env: &TestEnv, workspace: &Workspace, link: &str, target: &str) -> Uuid {
        let real = env.dir("Downloads").join("Boleto.pdf");
        std::fs::write(&real, b"%PDF-1.4\n").unwrap();
        let full = workspace.root().join(link);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(target.replace("{real}", real.to_str().unwrap()), &full)
            .unwrap();
        workspace.index_file(&rel(link)).unwrap().unwrap().id
    }

    #[test]
    fn moving_relative_symlink_to_other_dir_fails_with_relative_symlink() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed_link(
            &env,
            &workspace,
            "Pessoal/Boleto.pdf",
            "../../Downloads/Boleto.pdf",
        );
        env.dir("Folio/Contas");

        let result = workspace.move_document(id, Some(&rel("Contas")));

        assert!(
            matches!(result, Err(Error::RelativeSymlink(path)) if path == rel("Pessoal/Boleto.pdf"))
        );
        assert!(workspace.root().join("Pessoal/Boleto.pdf").is_symlink());
    }

    #[test]
    fn renaming_relative_symlink_in_same_dir_is_allowed() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed_link(
            &env,
            &workspace,
            "Pessoal/Boleto.pdf",
            "../../Downloads/Boleto.pdf",
        );

        let renamed = workspace.rename_document(id, "Boleto de novembro").unwrap();

        let link = workspace.root().join("Pessoal/Boleto de novembro.pdf");
        assert_eq!((renamed.valid, link.is_symlink()), (true, true));
    }

    #[test]
    fn moving_symlink_moves_the_link_and_leaves_target_untouched() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed_link(&env, &workspace, "Pessoal/Boleto.pdf", "{real}");
        env.dir("Folio/Contas");

        workspace.move_document(id, Some(&rel("Contas"))).unwrap();

        assert!(workspace.root().join("Contas/Boleto.pdf").is_symlink());
        assert!(env.home().join("Downloads/Boleto.pdf").is_file());
    }

    #[test]
    fn trashing_document_hides_it_from_the_interface() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Faculdade/Trabalho.pdf");

        workspace.trash_document(id).unwrap();

        assert!(!workspace.root().join("Faculdade/Trabalho.pdf").exists());
        assert_eq!(
            workspace.list_documents(Some(&rel("Faculdade"))).unwrap(),
            []
        );
    }

    #[test]
    fn operation_on_file_gone_from_disk_fails_with_document_not_found() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Trabalho.pdf");
        std::fs::remove_file(workspace.root().join("Trabalho.pdf")).unwrap();

        let result = workspace.rename_document(id, "Outro");

        assert!(matches!(result, Err(Error::DocumentNotFound(missing)) if missing == id));
    }

    #[test]
    fn renaming_dir_updates_paths_of_documents_inside_keeping_ids() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let direct = indexed(&workspace, "Faculdade/Plano.pdf");
        let nested = indexed(&workspace, "Faculdade/TCC/Trabalho.pdf");

        workspace
            .rename_dir(&rel("Faculdade"), "Universidade")
            .unwrap();

        assert_eq!(
            workspace.document(direct).unwrap().path,
            rel("Universidade/Plano.pdf")
        );
        assert_eq!(
            workspace.document(nested).unwrap().path,
            rel("Universidade/TCC/Trabalho.pdf")
        );
    }

    #[test]
    fn moving_dir_updates_paths_of_documents_inside_keeping_ids() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Faculdade/TCC/Trabalho.pdf");
        env.dir("Folio/Arquivo");

        workspace
            .move_dir(&rel("Faculdade/TCC"), Some(&rel("Arquivo")))
            .unwrap();

        assert_eq!(
            workspace.document(id).unwrap().path,
            rel("Arquivo/TCC/Trabalho.pdf")
        );
    }
}
