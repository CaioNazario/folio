//! The ODT reader (spec 16): the parts of an OpenDocument text package
//! translated into the document model.

#[cfg(test)]
pub(crate) mod test_odt;

mod body;
mod frames;
mod inlines;
mod layout_budget;
mod lists;
mod master_content;
mod page_geometry;
mod page_styles;
mod paragraph_style;
mod styles;
mod tables;
mod typography;
mod visual;
mod visual_blocks;
mod visual_frames;
mod visual_tables;

use super::{Element, MAX_PACKAGE_NODES, Package, ReadError, check_inflated, odf_metadata};
use crate::model::{Block, DocumentModel, Metadata};
use crate::size_limit::MAX_DOCUMENT_BYTES;
use frames::Media;
pub(crate) use master_content::{OdtFramePlacement, OdtLine, OdtPageArea, OdtPageText};
pub(crate) use page_styles::OdtPageMaster;
pub(crate) use paragraph_style::{ParagraphAlignment, ParagraphLength, ParagraphStyle};
pub(crate) use visual::{VisualContent, VisualFace, VisualParagraph, VisualRun};
pub(crate) use visual_blocks::{VisualBlock, VisualCell, VisualList, VisualTable};
pub(crate) use visual_frames::VisualImage;

#[derive(Debug)]
pub(crate) struct OdtPagedSource {
    pub(crate) model: DocumentModel,
    pub(crate) master: Option<OdtPageMaster>,
    pub(crate) blocks: Vec<VisualBlock>,
}
use styles::Styles;

/// The document model of an ODT file.
pub fn read_odt(bytes: &[u8]) -> Result<DocumentModel, ReadError> {
    read_odt_within(bytes, MAX_DOCUMENT_BYTES)
}

/// [`read_odt`], refusing a package whose parts inflate past `limit` bytes.
fn read_odt_within(bytes: &[u8], limit: u64) -> Result<DocumentModel, ReadError> {
    check_inflated(bytes, limit)?;
    let mut package = Package::open(bytes)?;
    let (content, document_styles) = layout_parts(&mut package)?;
    let styles = Styles::of(&content, document_styles.as_ref());
    let media = frames::media_of(&mut package, &content)?;
    let blocks = body_of(&content, &styles, &media)?;
    model(&mut package, &styles, blocks)
}

/// `content.xml` and `styles.xml`, within what composing them takes. The
/// parser stops at the node limit, so a huge tree is never built; the far
/// lower budget of composition is checked on the tree.
fn layout_parts(package: &mut Package) -> Result<(Element, Option<Element>), ReadError> {
    let content = package.xml_within("content.xml", MAX_PACKAGE_NODES)?;
    let document_styles = package.optional_xml_within("styles.xml", MAX_PACKAGE_NODES)?;
    let parts = std::iter::once(&content).chain(document_styles.iter());
    layout_budget::check(parts, layout_budget::COMPOSITION)?;
    Ok((content, document_styles))
}

fn model(
    package: &mut Package,
    styles: &Styles,
    blocks: Vec<Block>,
) -> Result<DocumentModel, ReadError> {
    let mut metadata = metadata_of(package)?;
    metadata.pages = metadata.pages.or(Some(pages_of(&blocks)));
    Ok(DocumentModel {
        metadata,
        blocks,
        typography: typography::typography_of(styles),
    })
}

fn body_of(content: &Element, styles: &Styles, media: &Media) -> Result<Vec<Block>, ReadError> {
    let text = body_text(content);
    match text {
        Some(text) => body::blocks_of(text, styles, media),
        None => Ok(Vec::new()),
    }
}

fn body_text(content: &Element) -> Option<&Element> {
    content.child("body")?.child("text")
}

/// Reads the body, visual text and page master used by the ODT composition.
pub(crate) fn read_odt_paged_source(bytes: &[u8]) -> Result<OdtPagedSource, ReadError> {
    check_inflated(bytes, MAX_DOCUMENT_BYTES)?;
    let mut package = Package::open(bytes)?;
    let (content, document_styles) = layout_parts(&mut package)?;
    let styles = Styles::of(&content, document_styles.as_ref());
    let media = frames::media_in(
        &mut package,
        std::iter::once(&content).chain(document_styles.iter()),
    )?;
    let blocks = body_of(&content, &styles, &media)?;
    let master = page_with_resources(&content, document_styles.as_ref(), &styles, &media)?;
    let visual = visual_body(&content, &styles, &media)?;
    Ok(OdtPagedSource {
        model: model(&mut package, &styles, blocks)?,
        master,
        blocks: visual,
    })
}

/// The visual blocks of the body, a second walk over the same pictures.
fn visual_body(
    content: &Element,
    styles: &Styles,
    media: &Media,
) -> Result<Vec<VisualBlock>, ReadError> {
    media.restart();
    match body_text(content) {
        Some(body) => visual_blocks::blocks_with(body, styles, media),
        None => Ok(Vec::new()),
    }
}

fn page_with_resources(
    content: &Element,
    document_styles: Option<&Element>,
    styles: &Styles,
    media: &Media,
) -> Result<Option<OdtPageMaster>, ReadError> {
    let Some(document_styles) = document_styles else {
        return Ok(None);
    };
    let mut page = page_styles::initial_page(content, document_styles, styles);
    if let Some(page) = &mut page {
        master_content::populate(document_styles, styles, media, page)?;
    }
    Ok(page)
}

/// The metadata of an ODT file, without building its document model.
pub fn read_odt_metadata(bytes: &[u8]) -> Result<Metadata, ReadError> {
    Ok(read_odt_paged_metadata(bytes)?.0)
}

/// [`read_odt_metadata`], and whether the page total was counted from the
/// page breaks instead of read from the file.
pub(crate) fn read_odt_paged_metadata(bytes: &[u8]) -> Result<(Metadata, bool), ReadError> {
    let mut package = Package::open(bytes)?;
    let mut metadata = metadata_of(&mut package)?;
    let counted = metadata.pages.is_none();
    if counted {
        // A body that cannot be read costs the estimate, not the properties.
        metadata.pages = Some(estimated_pages(&mut package).unwrap_or(1));
    }
    Ok((metadata, counted))
}

/// The `meta.xml` properties and the page count the editor saved, if any; a
/// saved zero counts as none. Fails on a `meta.xml` past
/// [`MAX_PACKAGE_NODES`].
fn metadata_of(package: &mut Package) -> Result<Metadata, ReadError> {
    let mut metadata = odf_metadata(package, MAX_PACKAGE_NODES)?;
    let meta = package.optional_xml_within("meta.xml", MAX_PACKAGE_NODES)?;
    let statistic = meta
        .as_ref()
        .and_then(|m| m.child("meta")?.child("document-statistic"));
    let saved = statistic.and_then(|s| s.attribute("page-count")?.parse().ok());
    metadata.pages = saved.filter(|pages| *pages > 0);
    Ok(metadata)
}

/// The pages counted from the explicit page breaks of the body, failing on a
/// part past the node limit: this runs without the file being opened.
fn estimated_pages(package: &mut Package) -> Result<u32, ReadError> {
    let mut part = |name| package.optional_xml_within(name, MAX_PACKAGE_NODES);
    let Some(content) = part("content.xml")? else {
        return Ok(1);
    };
    let document_styles = part("styles.xml")?;
    // Both the styles and the body expand far past the parts they come from.
    let parts = std::iter::once(&content).chain(document_styles.iter());
    layout_budget::check(parts, layout_budget::PAGE_COUNT)?;
    layout_budget::check_styles(&content, document_styles.as_ref())?;
    let styles = Styles::of(&content, document_styles.as_ref());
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
