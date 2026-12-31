//! Favorite documents, projects and folders of the workspace (spec 06).

use std::fs;

use rusqlite::Row;
use uuid::Uuid;

use crate::db::columns::uuid_column;
use crate::db::rebase::set_aside_bounds;
use crate::documents::Format;
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::{Error, Result};

/// What a favorite points to: a document by id, a directory by path.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(tag = "kind")]
#[ts(export)]
pub enum FavoriteTarget {
    Document { id: Uuid },
    Project { path: RelativePath },
    Folder { path: RelativePath },
}

/// A favorite as the sidebar shows it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct Favorite {
    pub id: Uuid,
    /// File or directory name; invalid UTF-8 bytes show as U+FFFD.
    pub name: String,
    pub target: FavoriteTarget,
    /// Format of a favorite document, for its icon; absent for directories.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub format: Option<Format>,
}

impl Workspace {
    /// Marks the document `id` as a favorite.
    pub fn add_favorite_document(&self, id: Uuid) -> Result<()> {
        self.document(id)?;
        self.insert_favorite(Some(id.to_string()), None)
    }

    /// Marks the project or folder at `path` as a favorite.
    pub fn add_favorite_dir(&self, path: &RelativePath) -> Result<()> {
        let full = path.resolve(self.root());
        fs::metadata(&full).map_err(|e| Error::io(&full, e))?;
        self.insert_favorite(None, Some(path))
    }

    /// Takes the favorite `id` off the list; nothing happens on disk.
    pub fn remove_favorite(&self, id: Uuid) -> Result<()> {
        self.conn()
            .execute("DELETE FROM favorites WHERE id = ?1", [id.to_string()])
            .map(drop)
            .map_err(|e| self.db_error(e))
    }

    /// Adds the document `id` to the favorites, or removes it if it is
    /// there. Returns whether it is a favorite now.
    pub fn toggle_favorite_document(&self, id: Uuid) -> Result<bool> {
        let sql = "DELETE FROM favorites WHERE document_id = ?1";
        if self.delete_favorites(sql, &id.to_string())? {
            return Ok(false);
        }
        self.add_favorite_document(id).map(|()| true)
    }

    /// Adds the project or folder at `path` to the favorites, or removes it if
    /// it is there. Returns whether it is a favorite now.
    pub fn toggle_favorite_dir(&self, path: &RelativePath) -> Result<bool> {
        if self.delete_favorites("DELETE FROM favorites WHERE path = ?1", path)? {
            return Ok(false);
        }
        self.add_favorite_dir(path).map(|()| true)
    }

    /// Favorites in the order they were added, without missing documents.
    pub fn favorites(&self) -> Result<Vec<Favorite>> {
        let conn = self.read_conn();
        let query = || -> rusqlite::Result<Vec<Favorite>> {
            let mut list = conn.prepare(LIST)?;
            list.query_map(set_aside_bounds(), favorite_row)?.collect()
        };
        query().map_err(|e| self.db_error(e))
    }

    /// Runs the `DELETE` in `sql` with `param`; whether it removed a row.
    fn delete_favorites(&self, sql: &str, param: &dyn rusqlite::ToSql) -> Result<bool> {
        let removed = self
            .conn()
            .execute(sql, [param])
            .map_err(|e| self.db_error(e))?;
        Ok(removed > 0)
    }

    fn insert_favorite(&self, document: Option<String>, path: Option<&RelativePath>) -> Result<()> {
        let params = (
            self.ids.new_id().to_string(),
            document,
            path,
            self.clock.now_millis(),
        );
        self.conn()
            .execute(INSERT, params)
            .map(drop)
            .map_err(|e| self.db_error(e))
    }
}

/// A favorite added again keeps its place: the unique indexes refuse it.
const INSERT: &str = "INSERT INTO favorites (id, document_id, path, added_at)
     VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING";

/// The path of a document favorite comes from its document, which must be
/// on disk. Ties in `added_at` keep the insertion order through `rowid`.
const LIST: &str = "SELECT f.id, f.document_id, coalesce(d.path, f.path), d.format
     FROM favorites f LEFT JOIN documents d ON d.id = f.document_id
     WHERE d.missing_since IS NULL
       -- Not the ones set aside with a folder in the trash (spec 06).
       AND (f.path IS NULL OR f.path < ?1 OR f.path >= ?2)
     ORDER BY f.added_at, f.rowid";

fn favorite_row(row: &Row<'_>) -> rusqlite::Result<Favorite> {
    let path: RelativePath = row.get(2)?;
    let target = match row.get::<_, Option<String>>(1)? {
        Some(_) => FavoriteTarget::Document {
            id: uuid_column(row, 1)?,
        },
        None => dir_target(path.clone()),
    };
    Ok(Favorite {
        id: uuid_column(row, 0)?,
        name: path.file_name().to_string_lossy().into_owned(),
        target,
        format: row.get(3)?,
    })
}

/// A directory at the root is a project; any deeper one is a folder.
fn dir_target(path: RelativePath) -> FavoriteTarget {
    match path.parent() {
        None => FavoriteTarget::Project { path },
        Some(_) => FavoriteTarget::Folder { path },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::test_docs::write_doc;
    use crate::indexing::{MISSING_RETENTION_MS, ScanOptions};
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str) -> Uuid {
        let path = write_doc(workspace, path, b"text");
        workspace.index_file(&path).unwrap().unwrap().id
    }

    fn rel(text: &str) -> RelativePath {
        RelativePath::from_bytes(text).unwrap()
    }

    fn project(path: &str) -> FavoriteTarget {
        FavoriteTarget::Project { path: rel(path) }
    }

    fn folder(path: &str) -> FavoriteTarget {
        FavoriteTarget::Folder { path: rel(path) }
    }

    fn names(workspace: &Workspace) -> Vec<String> {
        let favorites = workspace.favorites().unwrap();
        favorites
            .into_iter()
            .map(|favorite| favorite.name)
            .collect()
    }

    #[test]
    fn favorites_are_listed_in_insertion_order() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let zeta = indexed(&workspace, "Faculdade/Zeta.txt");
        let alfa = indexed(&workspace, "Alfa.txt");

        workspace.add_favorite_document(zeta).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade")).unwrap();
        workspace.add_favorite_document(alfa).unwrap();

        assert_eq!(names(&workspace), ["Zeta.txt", "Faculdade", "Alfa.txt"]);
    }

    #[test]
    fn adding_existing_favorite_again_changes_nothing() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Nota.txt");
        workspace.add_favorite_document(doc).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade")).unwrap();
        let before = workspace.favorites().unwrap();
        env.clock.set(5_000);

        workspace.add_favorite_dir(&rel("Faculdade")).unwrap();
        workspace.add_favorite_document(doc).unwrap();

        assert_eq!(workspace.favorites().unwrap(), before);
    }

    #[test]
    fn removing_favorite_takes_it_off_the_list() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Nota.txt");
        workspace.add_favorite_document(doc).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade")).unwrap();
        let first = workspace.favorites().unwrap()[0].id;

        workspace.remove_favorite(first).unwrap();

        assert_eq!(names(&workspace), ["Faculdade"]);
    }

    #[test]
    fn favorites_report_kind_name_and_target() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Prova/Nota.txt");
        workspace.add_favorite_document(doc).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade")).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade/Prova")).unwrap();

        assert_eq!(
            shown(&workspace),
            [
                ("Nota.txt".to_string(), FavoriteTarget::Document { id: doc }),
                ("Faculdade".to_string(), project("Faculdade")),
                ("Prova".to_string(), folder("Faculdade/Prova")),
            ]
        );
    }

    #[test]
    fn favoriting_unknown_document_fails_with_document_not_found() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let unknown = Uuid::from_u128(99);

        let result = workspace.add_favorite_document(unknown);

        assert!(matches!(result, Err(Error::DocumentNotFound(id)) if id == unknown));
    }

    #[test]
    fn favoriting_missing_dir_fails_with_not_found() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        let result = workspace.add_favorite_dir(&rel("Inexistente"));

        assert!(matches!(
            result,
            Err(Error::Io { source, .. }) if source.kind() == std::io::ErrorKind::NotFound
        ));
    }

    #[test]
    fn document_favorite_survives_rename_and_move_through_folio() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Rascunho.txt");
        workspace.add_favorite_document(doc).unwrap();

        workspace.rename_document(doc, "Final").unwrap();
        workspace.move_document(doc, None).unwrap();

        assert_eq!(
            shown(&workspace),
            [(
                "Final.txt".to_string(),
                FavoriteTarget::Document { id: doc }
            )]
        );
    }

    #[test]
    fn favorite_document_reports_its_format() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Dados.csv");
        workspace.add_favorite_document(doc).unwrap();

        let favorites = workspace.favorites().unwrap();

        assert_eq!(favorites[0].format, Some(Format::Csv));
    }

    #[test]
    fn favorite_images_report_jpeg_and_png_formats() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let files: [(&str, &[u8]); 2] = [
            ("A.jpg", b"\xff\xd8\xff\xe0"),
            ("B.png", b"\x89PNG\r\n\x1a\n"),
        ];
        for (name, bytes) in files {
            let path = write_doc(&workspace, name, bytes);
            let id = workspace.index_file(&path).unwrap().unwrap().id;
            workspace.add_favorite_document(id).unwrap();
        }

        let favorites = workspace.favorites().unwrap();

        let formats: Vec<_> = favorites.iter().map(|f| f.format).collect();
        assert_eq!(formats, [Some(Format::Jpeg), Some(Format::Png)]);
    }

    /// `(name, target)` of each favorite, without the favorite's own id.
    fn shown(workspace: &Workspace) -> Vec<(String, FavoriteTarget)> {
        let favorites = workspace.favorites().unwrap();
        favorites.into_iter().map(|f| (f.name, f.target)).collect()
    }

    #[test]
    fn document_favorite_survives_move_outside_folio_with_reconnection() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Nota.txt");
        workspace.add_favorite_document(doc).unwrap();
        let root = workspace.root();
        fs::create_dir(root.join("Trabalho")).unwrap();
        fs::rename(
            root.join("Faculdade/Nota.txt"),
            root.join("Trabalho/Ata.txt"),
        )
        .unwrap();

        workspace.reconcile_dir(Some(&rel("Trabalho"))).unwrap();

        assert_eq!(
            shown(&workspace),
            [("Ata.txt".to_string(), FavoriteTarget::Document { id: doc })]
        );
    }

    #[test]
    fn document_favorite_is_hidden_while_missing() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Faculdade/Nota.txt");
        workspace.add_favorite_document(doc).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade")).unwrap();

        workspace.trash_document(doc).unwrap();

        assert_eq!(names(&workspace), ["Faculdade"]);
    }

    #[test]
    fn document_favorite_leaves_with_purged_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Nota.txt");
        workspace.add_favorite_document(doc).unwrap();
        workspace.trash_document(doc).unwrap();
        env.clock.set(1_000 + MISSING_RETENTION_MS + 1);

        workspace.purge_expired_missing().unwrap();

        let rows: i64 = workspace
            .conn()
            .query_row("SELECT count(*) FROM favorites", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[test]
    fn dir_favorite_follows_rename_and_move_through_folio() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        fs::create_dir_all(workspace.root().join("Faculdade/Prova")).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade")).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade/Prova")).unwrap();

        workspace.rename_dir(&rel("Faculdade"), "Escola").unwrap();
        workspace.move_dir(&rel("Escola/Prova"), None).unwrap();

        assert_eq!(
            shown(&workspace),
            [
                ("Escola".to_string(), project("Escola")),
                ("Prova".to_string(), project("Prova")),
            ]
        );
    }

    #[test]
    fn dir_favorite_renamed_outside_folio_is_removed_by_scan() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let root = workspace.root();
        fs::create_dir_all(root.join("Faculdade")).unwrap();
        fs::create_dir_all(root.join("Trabalho")).unwrap();
        workspace.add_favorite_dir(&rel("Faculdade")).unwrap();
        workspace.add_favorite_dir(&rel("Trabalho")).unwrap();
        fs::rename(root.join("Faculdade"), root.join("Escola")).unwrap();

        let options = ScanOptions {
            remove_temp_files: false,
        };
        workspace.full_scan(options, &mut |_| {}).unwrap();

        assert_eq!(names(&workspace), ["Trabalho"]);
    }

    #[test]
    fn favorite_serializes_target_with_kind_tag() {
        let favorite = Favorite {
            id: Uuid::from_u128(1),
            name: "Prova".to_string(),
            target: FavoriteTarget::Folder {
                path: rel("A/Prova"),
            },
            format: None,
        };

        assert_eq!(
            serde_json::to_value(&favorite).unwrap(),
            serde_json::json!({
                "id": "00000000-0000-0000-0000-000000000001",
                "name": "Prova",
                "target": { "kind": "Folder", "path": [65, 47, 80, 114, 111, 118, 97] },
            })
        );
    }

    #[test]
    fn toggling_document_favorite_adds_then_removes() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Nota.txt");

        let added = workspace.toggle_favorite_document(doc).unwrap();
        let listed = names(&workspace);
        let removed = workspace.toggle_favorite_document(doc).unwrap();

        assert_eq!((added, listed), (true, vec!["Nota.txt".to_string()]));
        assert_eq!((removed, names(&workspace)), (false, vec![]));
    }

    #[test]
    fn toggling_dir_favorite_adds_then_removes() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        fs::create_dir(workspace.root().join("Faculdade")).unwrap();

        let added = workspace.toggle_favorite_dir(&rel("Faculdade")).unwrap();
        let listed = names(&workspace);
        let removed = workspace.toggle_favorite_dir(&rel("Faculdade")).unwrap();

        assert_eq!((added, listed), (true, vec!["Faculdade".to_string()]));
        assert_eq!((removed, names(&workspace)), (false, vec![]));
    }
}
