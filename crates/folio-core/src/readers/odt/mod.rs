//! The ODT reader (spec 16): the parts of an OpenDocument text package
//! translated into the document model.

#[cfg(test)]
pub(crate) mod test_odt;

mod body;
mod frames;
mod inlines;
mod lists;
mod styles;
mod tables;
mod typography;

use super::{Element, Package, ReadError, check_inflated, odf_metadata};
use crate::model::{Block, DocumentModel, Metadata};
use crate::size_limit::MAX_DOCUMENT_BYTES;
use frames::Media;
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
    let media = frames::media_of(&mut package, &content)?;
    let blocks = body_of(&content, &styles, &media)?;
    let mut metadata = metadata_of(&mut package)?;
    metadata.pages = metadata.pages.or(Some(pages_of(&blocks)));
    Ok(DocumentModel {
        metadata,
        blocks,
        typography: typography::typography_of(&styles),
    })
}

fn body_of(content: &Element, styles: &Styles, media: &Media) -> Result<Vec<Block>, ReadError> {
    let text = content.child("body").and_then(|body| body.child("text"));
    match text {
        Some(text) => body::blocks_of(text, styles, media),
        None => Ok(Vec::new()),
    }
}

/// The metadata of an ODT file, without building its document model.
pub fn read_odt_metadata(bytes: &[u8]) -> Result<Metadata, ReadError> {
    let mut package = Package::open(bytes)?;
    let mut metadata = metadata_of(&mut package)?;
    if metadata.pages.is_none() {
        // A body that cannot be read costs the estimate, not the properties.
        metadata.pages = Some(estimated_pages(&mut package).unwrap_or(1));
    }
    Ok(metadata)
}

/// The `meta.xml` properties and the page count the editor saved, if any.
fn metadata_of(package: &mut Package) -> Result<Metadata, ReadError> {
    let mut metadata = odf_metadata(package)?;
    let meta = package.optional_xml("meta.xml")?;
    let statistic = meta
        .as_ref()
        .and_then(|m| m.child("meta")?.child("document-statistic"));
    metadata.pages = statistic.and_then(|s| s.attribute("page-count")?.parse().ok());
    Ok(metadata)
}

/// The pages counted from the explicit page breaks of the body.
fn estimated_pages(package: &mut Package) -> Result<u32, ReadError> {
    let Some(content) = package.optional_xml("content.xml")? else {
        return Ok(1);
    };
    let styles = Styles::of(&content, package.optional_xml("styles.xml")?.as_ref());
    Ok(pages_of(&body_of(&content, &styles, &Media::default())?))
}

/// One page, plus one per page break.
fn pages_of(blocks: &[Block]) -> u32 {
    let breaks = blocks.iter().filter(|block| **block == Block::PageBreak);
    u32::try_from(breaks.count())
        .unwrap_or(u32::MAX)
        .saturating_add(1)
}

#[cfg(test)]
mod tests;
