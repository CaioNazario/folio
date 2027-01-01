//! Keeping the index in step with the disk (spec 05). The disk is always the
//! truth; the index only catches up with it.

mod batch;
mod disk;
pub(crate) use disk::is_document_file;
pub(crate) mod fs_id;
mod hashing;
#[cfg(all(test, unix))]
mod odd_entries_tests;
mod purge;
mod reach;
mod reconcile;
mod reconnect;
mod refresh;
#[cfg(test)]
mod renamed_tests;
mod scan;
#[cfg(test)]
mod scan_changes_tests;
mod sweep;

pub use purge::MISSING_RETENTION_MS;
pub use reconcile::ReconcileSummary;
pub use refresh::{ShownFolder, ShownSubfolder};
pub use scan::{ScanOptions, ScanProgress};
