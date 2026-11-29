//! Deletion always goes to the system trash, never permanent (guarantee 4).

use std::path::Path;

use crate::{Error, Result};

/// A place deleted items go to, from which the user can restore them.
pub trait Trash: Send + Sync {
    /// Moves `path` to the trash, or explains why it could not.
    fn send(&self, path: &Path) -> std::result::Result<(), String>;
}

/// Sends `path` to `trash`. If the trash fails, nothing is deleted: there is
/// no fallback to permanent deletion.
pub fn delete_to_trash(trash: &dyn Trash, path: &Path) -> Result<()> {
    trash.send(path).map_err(|reason| Error::TrashUnavailable {
        path: path.to_path_buf(),
        reason,
    })
}

/// The operating system trash (freedesktop spec on Linux, including the
/// per-mount `$topdir/.Trash-$uid`).
pub struct SystemTrash;

#[cfg(not(target_os = "android"))]
impl Trash for SystemTrash {
    fn send(&self, path: &Path) -> std::result::Result<(), String> {
        ::trash::delete(path).map_err(|error| error.to_string())
    }
}

/// Android has no system trash: deleting fails instead of being permanent.
#[cfg(target_os = "android")]
impl Trash for SystemTrash {
    fn send(&self, _path: &Path) -> std::result::Result<(), String> {
        Err("no system trash on Android".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::test_support::write_file;
    use crate::testing::{BrokenTrash, RecordingTrash};

    #[test]
    fn delete_sends_path_to_trash() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_file(dir.path(), "velho.txt", "conteúdo");
        let trash = RecordingTrash::default();

        delete_to_trash(&trash, &path).unwrap();

        assert_eq!(trash.sent(), [path]);
    }

    #[test]
    fn delete_fails_with_trash_unavailable_and_keeps_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_file(dir.path(), "velho.txt", "conteúdo");

        let result = delete_to_trash(&BrokenTrash, &path);

        assert!(matches!(result, Err(Error::TrashUnavailable { path: p, .. }) if p == path));
        assert!(path.exists());
    }
}
