//! The ODT reader (spec 16): the parts of an OpenDocument text package
//! translated into the document model.

#[cfg(test)]
pub(crate) mod test_odt;

mod body;
mod inlines;
mod lists;
mod styles;
mod tables;

use super::{Package, ReadError, check_inflated, odf_metadata};
use crate::model::{DocumentModel, Metadata};
use crate::size_limit::MAX_DOCUMENT_BYTES;
use styles::Styles;

/// The document model of an ODT file.
pub fn read_odt(bytes: &[u8]) -> Result<DocumentModel, ReadError> {
    read_odt_within(bytes, MAX_DOCUMENT_BYTES)
}

/// [`read_odt`], refusing a package whose parts inflate past `limit` bytes.
fn read_odt_within(bytes: &[u8], limit: u64) -> Result<DocumentModel, ReadError> {
    check_inflated(bytes, limit)?;
    let mut package = Package::open(bytes)?;
    let content = package.xml("content.xml")?;
    let styles = Styles::of(&content, package.optional_xml("styles.xml")?.as_ref());
    let text = content.child("body").and_then(|body| body.child("text"));
    Ok(DocumentModel {
        metadata: metadata_of(&mut package)?,
        blocks: match text {
            Some(text) => body::blocks_of(text, &styles)?,
            None => Vec::new(),
        },
        ..DocumentModel::default()
    })
}

/// The metadata of an ODT file, without building its document model.
pub fn read_odt_metadata(bytes: &[u8]) -> Result<Metadata, ReadError> {
    metadata_of(&mut Package::open(bytes)?)
}

/// The `meta.xml` properties and the pages: the count the editor saved or,
/// without one, a single page.
fn metadata_of(package: &mut Package) -> Result<Metadata, ReadError> {
    let mut metadata = odf_metadata(package)?;
    let meta = package.optional_xml("meta.xml")?;
    let statistic = meta
        .as_ref()
        .and_then(|m| m.child("meta")?.child("document-statistic"));
    let count = statistic.and_then(|s| s.attribute("page-count")?.parse().ok());
    metadata.pages = Some(count.unwrap_or(1));
    Ok(metadata)
}

#[cfg(test)]
mod tests;
