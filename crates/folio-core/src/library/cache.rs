//! The list of the library, kept between queries (spec 17, "Pesquisa e
//! filtros").

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rusqlite::Connection;

use super::document::Entry;
use super::query::read_entries;
use crate::Result;
use crate::workspace::Workspace;

/// The list already built, shared with the queries that are filtering it.
#[derive(Default)]
pub(crate) struct LibraryCache(Mutex<Option<Kept>>);

struct Kept {
    /// The rows written through the connection when the list was read. The
    /// workspace has a single connection, so any write moves this count.
    changes: u64,
    entries: Arc<[Entry]>,
}

impl LibraryCache {
    fn kept(&self) -> MutexGuard<'_, Option<Kept>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Workspace {
    /// The list of the library. No lock is left held, so filtering it blocks
    /// nobody.
    pub(super) fn library_entries(&self) -> Result<Arc<[Entry]>> {
        let conn = self.read_conn();
        let mut kept = self.library.kept();
        let changes = conn.total_changes();
        if let Some(list) = kept.as_ref().filter(|list| list.changes == changes) {
            return Ok(list.entries.clone());
        }
        // Dropped first, so two whole lists are not held at once.
        *kept = None;
        let entries = self.read_library(&conn)?;
        // A transaction still open may be rolled back, which leaves the count
        // where it is: what was read inside it is answered but never kept.
        if conn.is_autocommit() {
            let list = entries.clone();
            *kept = Some(Kept {
                changes,
                entries: list,
            });
        }
        Ok(entries)
    }

    fn read_library(&self, conn: &Connection) -> Result<Arc<[Entry]>> {
        let entries = read_entries(conn).map_err(|e| self.db_error(e))?;
        Ok(entries.into())
    }
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use uuid::Uuid;

    use super::super::{LibraryDocument, LibraryQuery};
    use crate::documents::test_docs::write_doc;
    use crate::paths::RelativePath;
    use crate::readers::test_docx::{app, core, docx_with};
    use crate::recents::ReadingPosition;
    use crate::workspace::Workspace;
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
        let path = write_doc(workspace, path, content);
        workspace.index_file(&path).unwrap().unwrap().id
    }

    fn documents(workspace: &Workspace) -> Vec<LibraryDocument> {
        let query = LibraryQuery::default();
        workspace.query_library(&query).unwrap().documents
    }

    fn listed(workspace: &Workspace) -> Vec<String> {
        let documents = documents(workspace).into_iter();
        documents.map(|document| document.name).collect()
    }

    /// What a listed document says of itself, of its project and of its reading.
    type Row = (String, Option<String>, Option<f64>);

    /// The only listed document.
    fn only(workspace: &Workspace) -> Row {
        let [document] = <[_; 1]>::try_from(documents(workspace)).unwrap();
        (document.title, document.project, document.progress)
    }

    fn row(title: &str, project: &str, progress: Option<f64>) -> Row {
        (title.to_string(), Some(project.to_string()), progress)
    }

    /// An unread DOCX of the project "Curso", titled "Tese" in its metadata.
    fn thesis_of_a_project(workspace: &Workspace) -> (RelativePath, Uuid) {
        let project = workspace.create_project("Curso").unwrap();
        let properties = core("<dc:title>Tese</dc:title>");
        let pages = app("<Pages>8</Pages>");
        let parts = [
            ("docProps/core.xml", properties.as_bytes()),
            ("docProps/app.xml", pages.as_bytes()),
        ];
        let id = indexed(workspace, "Curso/a.docx", &docx_with("", &parts));
        (project, id)
    }

    /// Deletes every document behind the workspace's own connection.
    fn delete_from_outside(workspace: &Workspace) {
        let outside = Connection::open(workspace.root().join(".folio/folio.db"));
        let deleted = outside.unwrap().execute("DELETE FROM documents", []);
        assert_eq!(deleted, Ok(1));
    }

    #[test]
    fn the_library_is_read_once_while_nothing_changes() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        indexed(&workspace, "a.md", b"a");
        assert_eq!(listed(&workspace), ["a.md"]);
        delete_from_outside(&workspace);
        assert_eq!(listed(&workspace), ["a.md"]);
    }

    #[test]
    fn any_write_to_the_workspace_refreshes_the_library() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let (project, id) = thesis_of_a_project(&workspace);
        assert_eq!(only(&workspace), row("a", "Curso", None));
        workspace.document_metadata(id).unwrap().unwrap();
        assert_eq!(only(&workspace), row("Tese", "Curso", None));
        workspace.record_opened(id).unwrap();
        let second_page = ReadingPosition::Page { page: 2 };
        workspace.save_position(id, second_page).unwrap();
        assert_eq!(only(&workspace), row("Tese", "Curso", Some(0.25)));
        workspace.rename_dir(&project, "Aulas").unwrap();
        assert_eq!(only(&workspace), row("Tese", "Aulas", Some(0.25)));
        indexed(&workspace, "b.md", b"b");
        assert_eq!(listed(&workspace).len(), 2);
    }

    #[test]
    fn a_list_read_during_a_rolled_back_batch_is_not_kept() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let batch = workspace.begin_batch().unwrap();
        indexed(&workspace, "a.md", b"a");
        assert_eq!(listed(&workspace), ["a.md"]);
        drop(batch);
        assert_eq!(listed(&workspace), [""; 0]);
    }

    #[test]
    fn each_workspace_keeps_its_own_library() {
        let env = TestEnv::new();
        let first = env.open_workspace();
        let second = Workspace::open(&env.dir("Outro"), &env.services).unwrap();
        indexed(&first, "a.md", b"a");
        indexed(&second, "b.md", b"b");
        assert_eq!(listed(&first), ["a.md"]);
        assert_eq!(listed(&second), ["b.md"]);
        assert_eq!(listed(&first), ["a.md"]);
    }
}
