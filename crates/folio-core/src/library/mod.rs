//! The library (spec 17): every document of the workspace with what Folio
//! knows about it, read from the database alone.

mod document;
mod query;
mod search;

#[cfg(test)]
mod tests;

pub use document::{LibraryDocument, LibraryResult};
pub use query::{LibraryQuery, LibraryScope};
