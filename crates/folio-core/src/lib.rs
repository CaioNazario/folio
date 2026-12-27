//! Folio business logic: workspace, documents, conversion and index.
//!
//! This crate does not depend on Tauri and is testable without running the app.

#![forbid(unsafe_code)]

pub mod bridge_error;
mod captions;
pub mod clock;
pub mod conversion;
pub mod covers;
pub mod db;
pub mod display;
pub mod documents;
pub mod epub;
mod error;
pub mod favorites;
pub mod folio_trash;
pub mod fonts;
pub mod ids;
pub mod images;
pub mod inbox;
pub mod indexing;
pub mod integrity;
pub mod library;
pub mod metadata;
pub mod model;
mod page_raster;
pub mod paths;
pub mod preferences;
pub mod privileges;
pub mod readers;
pub mod recents;
pub mod search;
pub mod services;
pub mod sharing;
pub mod sheets;
mod size_limit;
pub mod tables;
#[cfg(test)]
mod testing;
mod title_keys;
pub mod workspace;
pub mod writers;

pub use error::{DocumentRef, Error, Result};
