//! The image a book declares as its cover, read through its package
//! (spec 14) and within its limits.

use crate::display::ImageOutcome;
use crate::epub::{BookFiles, Fonts, opf_path, package_part};
use crate::readers::{Element, Package, ReadError, check_inflated};
use crate::size_limit::MAX_DOCUMENT_BYTES;

/// The bytes of the cover image of the EPUB `bytes`; `None` when it declares
/// none or the image is not within the limits.
pub(super) fn cover_image(bytes: &[u8]) -> Result<Option<Vec<u8>>, ReadError> {
    check_inflated(bytes, MAX_DOCUMENT_BYTES)?;
    let mut package = Package::open(bytes)?;
    let path = opf_path(&mut package)?;
    let opf = package_part(&mut package, &path)?;
    let Some(href) = cover_href(&opf) else {
        return Ok(None);
    };
    let fonts = Fonts::default();
    match BookFiles::new(&mut package, &fonts).image(&path, href) {
        ImageOutcome::Embedded { bytes, .. } => Ok(Some(bytes)),
        _ => Ok(None),
    }
}

/// The `href` of the manifest item `opf` declares as the cover: the one with
/// the EPUB 3 property, or the one the EPUB 2 `<meta name="cover">` names.
fn cover_href(opf: &Element) -> Option<&str> {
    let items = opf.descendants("item");
    let item = items.iter().find(|item| is_cover_image(item)).or_else(|| {
        let id = named_cover(opf)?;
        items.iter().find(|item| item.attribute("id") == Some(id))
    });
    item?.attribute("href")
}

fn is_cover_image(item: &Element) -> bool {
    let properties = item.attribute("properties").unwrap_or_default();
    properties.split_whitespace().any(|p| p == "cover-image")
}

/// The id `<meta name="cover">` points to.
fn named_cover(opf: &Element) -> Option<&str> {
    let metas = opf.descendants("meta");
    let meta = metas
        .into_iter()
        .find(|meta| meta.attribute("name") == Some("cover"));
    meta?.attribute("content")
}
