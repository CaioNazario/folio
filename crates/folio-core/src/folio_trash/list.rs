//! Listing the Folio trash (spec 11).

use super::purge::TRASH_RETENTION_MS;
use super::{TrashItem, TrashKind, TrashOrigin};
use crate::Result;
use crate::documents::Format;
use crate::paths::{RelativePath, os_bytes};
use crate::workspace::Workspace;

impl Workspace {
    /// The items in the trash, the most recently deleted first.
    pub fn list_trash(&self) -> Result<Vec<TrashItem>> {
        let conn = self.read_conn();
        let mut stmt = conn
            .prepare(
                "SELECT id, original_path, kind, origin, name, deleted_at FROM trash
                 ORDER BY deleted_at DESC, id DESC",
            )
            .map_err(|e| self.db_error(e))?;
        let items = stmt
            .query_map([], item_of)
            .and_then(Iterator::collect)
            .map_err(|e| self.db_error(e))?;
        Ok(items)
    }
}

fn item_of(row: &rusqlite::Row<'_>) -> rusqlite::Result<TrashItem> {
    let original: Option<RelativePath> = row.get(1)?;
    let deleted_at: i64 = row.get(5)?;
    let (kind, origin, name): (String, String, Vec<u8>) = (row.get(2)?, row.get(3)?, row.get(4)?);
    let kind = TrashKind::from_db(&kind);
    Ok(TrashItem {
        id: row.get(0)?,
        name: String::from_utf8_lossy(&name).into_owned(),
        kind,
        format: format_of(kind, &name),
        origin: TrashOrigin::from_db(&origin),
        original_path: original.map(|path| path.display()),
        deleted_at,
        purge_at: deleted_at + TRASH_RETENTION_MS,
    })
}

// A folder has no format, whatever its name says.
fn format_of(kind: TrashKind, name: &[u8]) -> Option<Format> {
    if kind == TrashKind::Dir {
        return None;
    }
    Format::from_name(os_bytes::from_bytes(name))
}

#[cfg(test)]
mod tests {
    use crate::documents::Format;
    use crate::documents::test_docs::write_doc;
    use crate::folio_trash::TRASH_RETENTION_MS;
    use crate::folio_trash::test_support::indexed;
    use crate::paths::RelativePath;
    use crate::workspace::test_env::TestEnv;

    #[test]
    fn list_trash_returns_items_newest_first() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let (first, second) = (indexed(&workspace, "A.pdf"), indexed(&workspace, "B.pdf"));
        env.clock.set(2_000);
        workspace.trash_document(first).unwrap();
        env.clock.set(3_000);
        workspace.trash_document(second).unwrap();

        let items = workspace.list_trash().unwrap();

        let names: Vec<_> = items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!(names, ["B.pdf", "A.pdf"]);
    }

    #[test]
    fn list_trash_reports_when_each_item_is_deleted_for_good() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "A.pdf");
        env.clock.set(5_000);
        workspace.trash_document(doc).unwrap();

        let items = workspace.list_trash().unwrap();

        assert_eq!(items[0].purge_at, 5_000 + TRASH_RETENTION_MS);
    }

    #[test]
    fn trash_item_crosses_the_bridge_in_camel_case() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "A.pdf");
        workspace.trash_document(doc).unwrap();

        let items = workspace.list_trash().unwrap();

        let json = serde_json::to_value(&items[0]).unwrap();
        let keys: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        assert!(
            keys.contains(&"purgeAt".to_string()) && keys.contains(&"originalPath".to_string())
        );
    }

    #[test]
    fn lists_the_format_of_a_document_from_its_name() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Foto.JPG");
        workspace.trash_document(doc).unwrap();

        let items = workspace.list_trash().unwrap();

        assert_eq!(items[0].format, Some(Format::Jpeg));
    }

    #[test]
    fn a_folder_in_the_trash_has_no_format() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Notas.pdf/a.txt", b"a");
        let folder = RelativePath::from_bytes("Notas.pdf").unwrap();
        workspace.delete_dir(&folder).unwrap();

        let items = workspace.list_trash().unwrap();

        assert_eq!(items[0].format, None);
    }
}
