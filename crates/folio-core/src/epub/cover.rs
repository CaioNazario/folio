//! The cover image an EPUB declares in its OPF.

use super::package::{opf_path, resolve};
use crate::readers::{Element, Package, ReadError, check_inflated};
use crate::size_limit::MAX_DOCUMENT_BYTES;

/// The bytes of the declared cover image of the EPUB `bytes`: the EPUB 3
/// `cover-image` item, else the EPUB 2 `<meta name="cover">` one. `None`
/// when the book declares none or the file is missing from the package.
pub(crate) fn cover_image(bytes: &[u8]) -> Result<Option<Vec<u8>>, ReadError> {
    check_inflated(bytes, MAX_DOCUMENT_BYTES)?;
    let mut package = Package::open(bytes)?;
    let path = opf_path(&mut package)?;
    let opf = package.xml(&path)?;
    let file = cover_href(&opf).and_then(|href| resolve(&path, href));
    match file {
        Some(file) => package.bytes(&file),
        None => Ok(None),
    }
}

fn cover_href(opf: &Element) -> Option<&str> {
    let items = opf.descendants("item");
    let declared = |item: &&&Element| {
        let properties = item.attribute("properties").unwrap_or_default();
        properties.split_whitespace().any(|p| p == "cover-image")
    };
    let item = items.iter().find(declared).copied();
    item.or_else(|| epub2_item(opf, &items))?.attribute("href")
}

/// The manifest item the EPUB 2 `<meta name="cover" content="id">` names.
fn epub2_item<'a>(opf: &Element, items: &[&'a Element]) -> Option<&'a Element> {
    let metas = opf.descendants("meta");
    let meta = metas
        .iter()
        .find(|m| m.attribute("name") == Some("cover"))?;
    let id = meta.attribute("content")?;
    items
        .iter()
        .copied()
        .find(|i| i.attribute("id") == Some(id))
}
