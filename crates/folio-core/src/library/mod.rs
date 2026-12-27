//! The library (spec 17): every document of the workspace with what Folio
//! knows about it, read from the database alone.

mod background;
mod cache;
mod counts;
mod document;
mod filter;
mod language;
mod passes;
mod period;
mod query;
mod search;

#[cfg(test)]
mod tests;

pub(crate) use cache::LibraryCache;
pub use counts::{FilterCounts, ValueCount};
pub use document::{LibraryDocument, LibraryResult};
pub(crate) use passes::Passes;
pub use query::{LibraryQuery, LibraryScope, ModifiedPeriod};
