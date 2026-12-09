//! What Folio keeps in `.folio/` is for its owner only (spec 02): the
//! database holds file names, recents and favorites.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// `rwx` for the owner alone.
const PRIVATE_DIR_MODE: u32 = 0o700;
/// `rw` for the owner alone.
const PRIVATE_FILE_MODE: u32 = 0o600;

/// Creates `path` (not its parents) readable by its owner alone.
pub(crate) fn create_private_dir(path: &Path) -> io::Result<()> {
    DirBuilder::new().mode(PRIVATE_DIR_MODE).create(path)
}

/// Makes sure the file `path` exists and is readable by its owner alone,
/// without touching what is in it. Made before SQLite opens its database, so
/// the `-wal` and `-shm` files it creates later inherit the same mode.
pub(crate) fn ensure_private_file(path: &Path) -> io::Result<()> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .mode(PRIVATE_FILE_MODE)
        .open(path)?;
    restrict(path, PRIVATE_FILE_MODE)
}

/// Takes the group and others' access off an existing directory, if it is
/// ours to change.
pub(crate) fn tighten_dir(path: &Path) -> io::Result<()> {
    restrict(path, PRIVATE_DIR_MODE)
}

/// Sets `mode` on something that already exists. Another user's file (a
/// workspace in a shared folder) cannot be changed, and is left as it is.
fn restrict(path: &Path, mode: u32) -> io::Result<()> {
    match fs::set_permissions(path, fs::Permissions::from_mode(mode)) {
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Ok(()),
        result => result,
    }
}
