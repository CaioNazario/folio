//! The RTF reader (spec 15): RTF bytes to the document model, with its own
//! tokenizer, codepages and destinations.

mod document;
mod encoding;
mod fields;
mod info;
mod lists;
mod pict;
mod reader;
mod state;
mod tables;
mod tokens;
mod words;

use reader::Reader;

use crate::model::{DocumentModel, Metadata};
use crate::readers::ReadError;

/// The document model of the RTF `bytes`.
pub fn read_rtf(bytes: &[u8]) -> Result<DocumentModel, ReadError> {
    Reader::new(bytes).read()
}

/// The metadata of the RTF `bytes`, from its `\info` group alone.
pub fn read_rtf_metadata(bytes: &[u8]) -> Result<Metadata, ReadError> {
    Reader::new(bytes).metadata()
}

#[cfg(test)]
mod tests;
