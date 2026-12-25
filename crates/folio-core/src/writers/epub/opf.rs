//! The OPF 3.0 package document: metadata, manifest and spine.

use super::Book;
use super::text::xml;
use crate::writers::w3cdtf;

/// The manifest property of the cover image.
const COVER: &str = "cover-image";

/// A file of the manifest.
pub struct Item {
    /// Relative to `EPUB/`.
    pub href: String,
    pub media_type: &'static str,
    /// Whether it is read in the spine.
    pub in_spine: bool,
    /// The manifest `properties`.
    pub properties: Option<&'static str>,
}

impl Item {
    pub fn chapter(href: String) -> Self {
        Self {
            href,
            media_type: "application/xhtml+xml",
            in_spine: true,
            properties: None,
        }
    }

    /// A file the chapters use, outside the spine.
    pub fn resource(href: String, media_type: &'static str) -> Self {
        Self {
            href,
            media_type,
            in_spine: false,
            properties: None,
        }
    }

    /// The image of the cover.
    pub fn cover(href: String) -> Self {
        Self {
            properties: Some(COVER),
            ..Self::resource(href, "image/jpeg")
        }
    }

    fn is_cover(&self) -> bool {
        self.properties == Some(COVER)
    }

    pub fn nav() -> Self {
        Self {
            properties: Some("nav"),
            ..Self::resource("nav.xhtml".to_string(), "application/xhtml+xml")
        }
    }
}

/// The package document of `book`, listing `items`.
pub fn package_document(book: &Book, items: &[Item]) -> String {
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            r#"<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">"#,
            r#"<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">{}</metadata>"#,
            "<manifest>{}</manifest><spine>{}</spine></package>",
        ),
        [metadata(book), cover_meta(items)].concat(),
        manifest(items),
        spine(items),
    )
}

fn metadata(book: &Book) -> String {
    let identifier = format!("urn:uuid:{}", book.identifier);
    let own = [
        format!(r#"<dc:identifier id="uid">{identifier}</dc:identifier>"#),
        element("dc:title", &book.title),
        element("dc:language", &book.language),
    ];
    let modified = w3cdtf(book.modified_at).unwrap_or_default();
    let modified = format!(r#"<meta property="dcterms:modified">{modified}</meta>"#);
    [own.concat(), described(book), modified].concat()
}

/// Names the cover for readers older than the manifest property.
fn cover_meta(items: &[Item]) -> String {
    let cover = items.iter().position(Item::is_cover);
    let meta = |index| format!(r#"<meta name="cover" content="item-{index}"/>"#);
    cover.map(meta).unwrap_or_default()
}

/// What the book's metadata says of it.
fn described(book: &Book) -> String {
    let metadata = &book.metadata;
    let created = metadata.created_at.and_then(w3cdtf);
    let fields = [
        ("dc:creator", metadata.author.as_deref()),
        ("dc:description", metadata.subject.as_deref()),
        ("dc:date", created.as_deref()),
    ];
    let keywords = metadata.keywords.iter();
    let subjects = keywords.map(|keyword| ("dc:subject", Some(keyword.as_str())));
    let set = fields.into_iter().chain(subjects);
    let set = set.filter_map(|(name, value)| Some((name, value?)));
    set.filter(|(_, value)| !value.trim().is_empty())
        .map(|(name, value)| element(name, value))
        .collect()
}

fn element(name: &str, value: &str) -> String {
    format!("<{name}>{}</{name}>", xml(value))
}

fn manifest(items: &[Item]) -> String {
    let entries = items.iter().enumerate().map(manifest_item);
    entries.collect()
}

fn manifest_item((index, item): (usize, &Item)) -> String {
    let properties = item.properties.map(|p| format!(r#" properties="{p}""#));
    format!(
        r#"<item id="item-{index}" href="{}" media-type="{}"{}/>"#,
        item.href,
        item.media_type,
        properties.unwrap_or_default()
    )
}

fn spine(items: &[Item]) -> String {
    let read = items.iter().enumerate().filter(|(_, item)| item.in_spine);
    read.map(|(index, _)| format!(r#"<itemref idref="item-{index}"/>"#))
        .collect()
}
