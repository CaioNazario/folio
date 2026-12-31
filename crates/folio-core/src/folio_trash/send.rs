//! Sending an item to the Folio trash (spec 11, "Excluir").

use std::fs;
use std::io;
use std::path::Path;

use rusqlite::Connection;
use uuid::Uuid;

use super::{TrashKind, TrashOrigin};
use crate::integrity::{move_by_copy, rename_no_replace};
use crate::paths::RelativePath;
use crate::workspace::{Workspace, refuse_symlink};
use crate::{Error, Result};

/// What is recorded about the item sent to the trash.
pub(crate) struct Entry<'a> {
    pub kind: TrashKind,
    pub origin: TrashOrigin,
    /// Where it was in the workspace; `None` for a file of the inbox.
    pub original: Option<&'a RelativePath>,
}

impl Workspace {
    /// `.folio/trash/`, the home of the Folio trash.
    pub(crate) fn trash_dir(&self) -> std::path::PathBuf {
        self.root().join(".folio").join("trash")
    }

    /// Moves `from` into its own folder of the Folio trash and records it.
    /// If the move fails nothing was deleted; if only the record fails the
    /// item stays in the trash and the orphan scan finds it (spec 11).
    pub(crate) fn send_to_trash(&self, from: &Path, entry: Entry<'_>) -> Result<Uuid> {
        let moved = self.move_to_trash(from)?;
        let now = self.clock.now_millis();
        self.update_index_after_disk(|conn| self.record_trashed(conn, &moved, &entry, now));
        Ok(moved.id)
    }

    /// The disk half of [`Self::send_to_trash`], for who holds the connection
    /// across it: it does not take it.
    pub(crate) fn move_to_trash(&self, from: &Path) -> Result<Moved> {
        let name = from
            .file_name()
            .ok_or_else(|| Error::io(from, io::ErrorKind::InvalidInput))?;
        // A planted link would send the item out of the workspace.
        refuse_symlink(&self.trash_dir())?;
        let id = self.ids.new_id();
        let dir = self.trash_dir().join(id.to_string());
        fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
        if let Err(error) = move_into(from, &dir) {
            let _ = fs::remove_dir(&dir);
            return Err(error);
        }
        let name = os_bytes_of(name);
        Ok(Moved { id, name })
    }

    /// The index half: the row of the item already in the trash.
    pub(crate) fn record_trashed(
        &self,
        conn: &Connection,
        moved: &Moved,
        entry: &Entry<'_>,
        deleted_at: i64,
    ) -> rusqlite::Result<()> {
        conn.execute(
            "INSERT INTO trash (id, original_path, kind, origin, name, deleted_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (
                moved.id.to_string(),
                entry.original,
                entry.kind.as_str(),
                entry.origin.as_str(),
                &moved.name,
                deleted_at,
            ),
        )
        .map(drop)
    }
}

/// What [`Workspace::move_to_trash`] put in the trash.
pub(crate) struct Moved {
    id: Uuid,
    name: Vec<u8>,
}

impl Moved {
    /// The id of the trash item, as the index stores it.
    pub(crate) fn item(&self) -> String {
        self.id.to_string()
    }
}

/// Renames `from` into `dir`; a file on another filesystem is copied and
/// checked first (guarantee 3).
fn move_into(from: &Path, dir: &Path) -> Result<()> {
    let name = from.file_name().unwrap_or_default();
    match rename_no_replace(from, &dir.join(name)) {
        Err(error) if error.crosses_devices() && from.is_file() => {
            move_by_copy(from, dir).map(drop)
        }
        moved => moved,
    }
}

fn os_bytes_of(name: &std::ffi::OsStr) -> Vec<u8> {
    crate::paths::os_bytes::as_bytes(name).to_vec()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::documents::test_docs::write_doc;
    use crate::folio_trash::test_support::{indexed, rows};
    use crate::paths::RelativePath;
    use crate::workspace::test_env::TestEnv;

    #[test]
    fn trash_document_moves_file_into_folio_trash() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");

        workspace.trash_document(doc).unwrap();

        let id = &rows(&workspace)[0].id;
        let kept = workspace
            .root()
            .join(".folio/trash")
            .join(id)
            .join("Trabalho.pdf");
        assert_eq!(fs::read(kept).unwrap(), b"%PDF-1.7\n");
        assert!(!workspace.root().join("Faculdade/Trabalho.pdf").exists());
    }

    #[test]
    fn trash_document_records_where_it_came_from_and_when() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        env.clock.set(5_000);

        workspace.trash_document(doc).unwrap();

        let [row] = rows(&workspace).try_into().unwrap();
        let from = row.original_path.as_deref();
        assert_eq!(from, Some(&b"Faculdade/Trabalho.pdf"[..]));
        let facts = (row.kind.as_str(), row.origin.as_str(), row.deleted_at);
        assert_eq!(facts, ("document", "workspace", 5_000));
        assert_eq!(row.name, b"Trabalho.pdf");
    }

    #[test]
    fn trashed_document_leaves_interface_and_is_missing_in_index() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        env.clock.set(7_000);

        workspace.trash_document(doc).unwrap();

        let folder = RelativePath::from_bytes("Faculdade").unwrap();
        assert!(workspace.list_documents(Some(&folder)).unwrap().is_empty());
        let missing: Option<i64> = workspace
            .conn()
            .query_row(
                "SELECT missing_since FROM documents WHERE id = ?1",
                [doc.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(missing, Some(7_000));
    }

    #[test]
    fn trash_dir_moves_whole_folder_into_folio_trash() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Faculdade/TCC/nota.txt", b"anotacao");

        workspace
            .delete_dir(&RelativePath::from_bytes("Faculdade").unwrap())
            .unwrap();

        let [row] = rows(&workspace).try_into().unwrap();
        let kept = workspace.root().join(".folio/trash").join(&row.id);
        assert_eq!(
            fs::read(kept.join("Faculdade/TCC/nota.txt")).unwrap(),
            b"anotacao"
        );
        assert!(!workspace.root().join("Faculdade").exists());
        assert_eq!(
            (row.kind, row.original_path),
            ("dir".to_string(), Some(b"Faculdade".to_vec()))
        );
    }

    #[test]
    fn trash_document_refuses_a_symlinked_trash_dir() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Trabalho.pdf");
        let elsewhere = env.dir("Elsewhere");
        let link = workspace.root().join(".folio/trash");
        let _ = fs::remove_dir_all(&link);
        std::os::unix::fs::symlink(&elsewhere, &link).unwrap();

        let result = workspace.trash_document(doc);

        assert!(matches!(result, Err(crate::Error::UnsafeStateDir(path)) if path == link));
        assert!(workspace.root().join("Faculdade/Trabalho.pdf").is_file());
        assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
    }
}
