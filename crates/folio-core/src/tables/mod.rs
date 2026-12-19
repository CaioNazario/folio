//! CSV and TSV tables, read in pieces (spec 12): the file is never loaded
//! whole, so its size does not limit it.

#[cfg(test)]
mod acceptance_tests;
mod chunk;
mod commands;
mod encoding;
mod feed;
mod header;
mod index;
mod limits;
mod probe;
mod rows;
mod separator;
mod session;
mod settings;
mod summary;
mod types;
mod wide;

pub use encoding::TableEncoding;
pub(crate) use header::{column_names, looks_like_header};
pub use limits::TableLimits;
pub use rows::{CellKind, TableCell};
pub use separator::TableSeparator;
pub use session::TableSessions;
pub(crate) use summary::table_metadata;
pub use types::{HeaderCellMetadata, TableInfo, TableRows};
