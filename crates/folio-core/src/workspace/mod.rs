//! The workspace: a vault-style directory marked by `.folio/`, its projects
//! and folders (spec 03).

mod app_storage_store;
pub(crate) mod checked_dir;
mod chosen;
pub(crate) mod connection;
mod contents;
mod default_dir;
#[cfg(test)]
mod delete_tests;
pub(crate) mod icons;
pub(crate) mod listing;
mod meta;
mod name;
mod open;
pub(crate) mod ops;
mod public_migration;
mod schema;
mod session;
mod slot;
mod storage_access;
mod store;
mod summary;
#[cfg(test)]
pub(crate) mod test_env;
pub(crate) mod validate;

pub use app_storage_store::AppStorageStore;
pub use contents::{DirContents, FolderEntry};
pub use default_dir::{android_workspace_dir, default_workspace_dir};
pub use listing::{DirEntry, DirKind};
pub use name::{InvalidName, validate_name};
pub use open::Workspace;
pub use public_migration::{MigrationOutcome, migrate_to_public};
pub use slot::{Opened, WorkspaceSlot};
pub use storage_access::StorageAccess;
pub use store::{FolioDirStore, WorkspaceState, WorkspaceStore};
pub(crate) use store::{create_dir_if_missing, refuse_symlink};
pub use summary::WorkspaceSummary;
