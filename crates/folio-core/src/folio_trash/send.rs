//! Sending an item to the Folio trash (spec 11, "Excluir").

use std::fs;
use std::io;
use std::path::Path;

use uuid::Uuid;

use super::{Kind, Origin};
use crate::integrity::{move_by_copy, rename_no_replace};
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::{Error, Result};

/// What is recorded about the item sent to the trash.
pub(crate) struct Entry<'a> {
    pub kind: Kind,
    pub origin: Origin,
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
        let name = from
            .file_name()
            .ok_or_else(|| Error::io(from, io::ErrorKind::InvalidInput))?;
        let id = self.ids.new_id();
        let dir = self.trash_dir().join(id.to_string());
        fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))?;
        if let Err(error) = move_into(from, &dir) {
            let _ = fs::remove_dir(&dir);
            return Err(error);
        }
        self.record_trashed(id, os_bytes_of(name), &entry);
        Ok(id)
    }

    fn record_trashed(&self, id: Uuid, name: Vec<u8>, entry: &Entry<'_>) {
        let now = self.clock.now_millis();
        self.update_index_after_disk(|conn| {
            conn.execute(
                "INSERT INTO trash (id, original_path, kind, origin, name, deleted_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (
                    id.to_string(),
                    entry.original,
                    entry.kind.as_str(),
                    entry.origin.as_str(),
                    name,
                    now,
                ),
            )
            .map(drop)
        });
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
