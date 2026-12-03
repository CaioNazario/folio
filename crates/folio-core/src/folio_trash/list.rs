//! Listing the Folio trash (spec 11).

use super::{TrashItem, TrashKind, TrashOrigin};
use crate::Result;
use crate::paths::RelativePath;
use crate::workspace::Workspace;

impl Workspace {
    /// The items in the trash, the most recently deleted first.
    pub fn list_trash(&self) -> Result<Vec<TrashItem>> {
        let conn = self.conn();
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
    let (kind, origin, name): (String, String, Vec<u8>) = (row.get(2)?, row.get(3)?, row.get(4)?);
    Ok(TrashItem {
        id: row.get(0)?,
        name: String::from_utf8_lossy(&name).into_owned(),
        kind: TrashKind::from_db(&kind),
        origin: TrashOrigin::from_db(&origin),
        original_path: original.map(|path| path.display()),
        deleted_at: row.get(5)?,
    })
}

#[cfg(test)]
mod tests {
    use crate::folio_trash::test_support::indexed;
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
}
