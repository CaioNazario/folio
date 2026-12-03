//! Checks a directory must pass before it can be opened as a workspace.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use rustix::fs::{Access, access};

use crate::{Error, Result};

/// The directory that marks a workspace.
pub const FOLIO_DIR: &str = ".folio";

/// Fails unless `root` can be opened as a workspace. `home` is refused like
/// `/`: scanning it would index the whole user directory.
pub fn validate_root(root: &Path, home: &Path) -> Result<()> {
    if !root.is_dir() {
        return Err(Error::WorkspaceNotFound(root.to_path_buf()));
    }
    // Before the permission check: `/` is never writable, but the reason to
    // refuse it is that scanning it would index the whole system.
    if is_filesystem_root(root) || same_dir(root, home) {
        return Err(Error::ForbiddenRoot(root.to_path_buf()));
    }
    if access(root, Access::READ_OK | Access::WRITE_OK | Access::EXEC_OK).is_err() {
        return Err(Error::PermissionDenied(root.to_path_buf()));
    }
    if is_world_writable(root) {
        return Err(Error::WorldWritableRoot(root.to_path_buf()));
    }
    if let Some(ancestor) = enclosing_workspace(root) {
        return Err(Error::NestedWorkspace { ancestor });
    }
    Ok(())
}

/// The nearest ancestor of `root` that is itself a workspace: one whose
/// `.folio` is a real directory (a symlink is never opened, so it marks nothing).
fn enclosing_workspace(root: &Path) -> Option<PathBuf> {
    root.ancestors()
        .skip(1)
        .find(|ancestor| is_real_dir(&ancestor.join(FOLIO_DIR)))
        .map(Path::to_path_buf)
}

/// Any user of the machine can write in the directory, sticky bit or not: in
/// a place like `/tmp` another user could plant links Folio would follow.
fn is_world_writable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.permissions().mode() & 0o002 != 0)
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}

/// `/`, however it is spelled: `/..` has a parent as text, but resolves to `/`.
fn is_filesystem_root(path: &Path) -> bool {
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    canonical.parent().is_none()
}

/// Compares canonical forms, so `~/x/..` or a symlink to the home still match.
fn same_dir(a: &Path, b: &Path) -> bool {
    let canonical = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    canonical(a) == canonical(b)
}
