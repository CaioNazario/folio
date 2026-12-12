//! EPUBs written in the tests (spec 14: no book is versioned).

use crate::readers::test_docx::zip_of;

/// A chapter of a test EPUB: its path in the package, from the OPF folder,
/// its manifest `properties` and its content.
pub struct Chapter<'a> {
    pub href: &'a str,
    pub media_type: &'a str,
    /// Attributes added to the `itemref` (`linear="no"`, `properties=…`).
    pub itemref: &'a str,
    /// Attributes added to the manifest `item` (`fallback=…`).
    pub item: &'a str,
    pub content: String,
}

/// An XHTML chapter `href` whose `<body>` is `body`.
pub fn xhtml<'a>(href: &'a str, title: &str, body: &str) -> Chapter<'a> {
    Chapter {
        href,
        media_type: "application/xhtml+xml",
        itemref: "",
        item: "",
        content: format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>{title}</title></head><body>{body}</body></html>"#
        ),
    }
}

/// The parts of a test book.
#[derive(Default)]
pub struct Book<'a> {
    pub chapters: Vec<Chapter<'a>>,
    /// Elements added to the OPF `<metadata>`.
    pub metadata: &'a str,
    /// Items added to the manifest, as written.
    pub items: &'a str,
    /// Attributes added to `<spine>` (`toc="ncx"`).
    pub spine: &'a str,
    /// Other entries of the package, as (path from the root, content).
    pub files: Vec<(&'a str, Vec<u8>)>,
    /// The `version` of the package.
    pub version: &'a str,
    /// The unique identifier; empty is a `urn:uuid:`.
    pub identifier: &'a str,
}

/// The EPUB of `book`, with its OPF at `OEBPS/content.opf`.
pub fn epub(book: &Book) -> Vec<u8> {
    let opf = opf(book);
    let chapters: Vec<(String, &[u8])> = book
        .chapters
        .iter()
        .map(|c| (format!("OEBPS/{}", c.href), c.content.as_bytes()))
        .collect();
    let mut entries: Vec<(&str, &[u8])> = vec![
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", CONTAINER.as_bytes()),
        ("OEBPS/content.opf", opf.as_bytes()),
    ];
    entries.extend(chapters.iter().map(|(path, bytes)| (path.as_str(), *bytes)));
    entries.extend(
        book.files
            .iter()
            .map(|(path, bytes)| (*path, bytes.as_slice())),
    );
    zip_of(&entries)
}

pub const CONTAINER: &str = r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

fn opf(book: &Book) -> String {
    let version = or(book.version, "3.0");
    let identifier = or(
        book.identifier,
        "urn:uuid:12345678-1234-1234-1234-123456789abc",
    );
    let spine_attributes = if book.spine.is_empty() {
        String::new()
    } else {
        format!(" {}", book.spine)
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><package xmlns="http://www.idpf.org/2007/opf" version="{version}" unique-identifier="uid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">{identifier}</dc:identifier>{}</metadata><manifest>{}{}</manifest><spine{spine_attributes}>{}</spine></package>"#,
        book.metadata,
        manifest(book),
        book.items,
        spine(book),
    )
}

/// `value`, or `default` when it is empty.
fn or<'a>(value: &'a str, default: &'a str) -> &'a str {
    if value.is_empty() { default } else { value }
}

fn manifest(book: &Book) -> String {
    let item = |(n, c): (u32, &Chapter)| {
        format!(
            r#"<item id="c{n}" href="{}" media-type="{}" {}/>"#,
            c.href, c.media_type, c.item
        )
    };
    (1..).zip(&book.chapters).map(item).collect()
}

fn spine(book: &Book) -> String {
    let itemref = |(n, c): (u32, &Chapter)| format!(r#"<itemref idref="c{n}" {}/>"#, c.itemref);
    (1..).zip(&book.chapters).map(itemref).collect()
}

/// A fixed-layout page `href` of `width` x `height`, from its viewport.
pub fn fixed_page(href: &str, width: u32, height: u32) -> Chapter<'_> {
    let viewport = format!(r#"<meta name="viewport" content="width={width}, height={height}"/>"#);
    Chapter {
        content: format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>p</title>{viewport}</head><body><p>página</p></body></html>"#
        ),
        ..xhtml(href, "", "")
    }
}
