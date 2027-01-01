//! The package of an EPUB (spec 14, "Pacote"): the container, the OPF and
//! the paths of its resources.

use percent_encoding::percent_decode_str;

use super::fonts::Fonts;
use super::layout::{Layout, book_layout, itemref_layout, page_size, set_page_sizes};
use super::manifest::Manifest;
use crate::readers::{Element, Package, ReadError};

/// What the OPF says of a book: its chapters, in reading order.
#[derive(Debug)]
pub struct Opf {
    /// The chapters, in the order of the spine.
    pub chapters: Vec<SpineChapter>,
    /// The path of the EPUB 3 navigation document, if any.
    pub nav: Option<String>,
    /// The path of the EPUB 2 NCX, if any.
    pub ncx: Option<String>,
    pub fonts: Fonts,
}

impl Opf {
    /// The chapter, from 1, and the anchor `href`, relative to the file at
    /// `base`, leads to.
    pub fn target(&self, base: &str, href: &str) -> (Option<u32>, Option<String>) {
        let (file, anchor) = href.split_once('#').unwrap_or((href, ""));
        let anchor = (!anchor.is_empty()).then(|| anchor.to_string());
        let path = resolve(base, file);
        let index = self
            .chapters
            .iter()
            .position(|c| Some(&c.path) == path.as_ref());
        (index.map(|i| i as u32 + 1), anchor)
    }
}

/// A chapter of the spine.
#[derive(Debug, Clone, PartialEq)]
pub struct SpineChapter {
    /// Its path in the package.
    pub path: String,
    pub layout: Layout,
    /// The size of a fixed-layout page, in CSS pixels.
    pub page: Option<(u32, u32)>,
}

/// The most nodes (elements, attributes and texts) a part of the package may
/// give when read for what it says of the book. Past it, the container, the
/// OPF, the NCX, the navigation and the encryption are refused; a chapter read
/// for a page size or a title is cut short. A chapter read to be shown has no
/// such limit.
pub(crate) use crate::readers::MAX_PACKAGE_NODES;

/// The part `path` of the package as an XML tree, within the node limit.
pub fn package_part(package: &mut Package, path: &str) -> Result<Element, ReadError> {
    package.xml_within(path, MAX_PACKAGE_NODES)
}

/// [`package_part`], or `None` when the part is missing.
pub fn optional_package_part(
    package: &mut Package,
    path: &str,
) -> Result<Option<Element>, ReadError> {
    package.optional_xml_within(path, MAX_PACKAGE_NODES)
}

/// The start of the part `path`, up to the node limit: for what sits there, a
/// page size or a title, which a part too large still gives. `None` when the
/// part is missing.
pub fn optional_package_head(
    package: &mut Package,
    path: &str,
) -> Result<Option<Element>, ReadError> {
    package.optional_xml_head(path, MAX_PACKAGE_NODES)
}

/// The most bytes the paths of the chapters may add up to: each `itemref`
/// keeps its own copy, so one long `href` listed many times costs far more
/// than the OPF that holds it. Ten thousand chapters with paths of 200 bytes
/// take 2 MB.
pub const MAX_SPINE_PATH_BYTES: usize = 16 * 1024 * 1024;

/// Reads the OPF at `path`.
pub fn read_opf(package: &mut Package, path: &str) -> Result<Opf, ReadError> {
    // The tree of the OPF is dropped here, before other parts are read.
    let mut opf = outline(&package_part(package, path)?, path)?;
    set_page_sizes(&mut opf.chapters, |path| page_size(package, path));
    opf.fonts.list_obfuscated(package);
    Ok(opf)
}

/// What the tree of the OPF at `path` says by itself.
fn outline(opf: &Element, path: &str) -> Result<Opf, ReadError> {
    let chapters = spine_chapters(opf, path, MAX_SPINE_PATH_BYTES)?;
    if chapters.is_empty() {
        return Err(ReadError::Failed("the spine has no chapter".into()));
    }
    let (nav, ncx) = navigation(opf, path);
    Ok(Opf {
        chapters,
        nav,
        ncx,
        fonts: Fonts::keys(opf),
    })
}

/// The paths of the EPUB 3 navigation document and of the EPUB 2 NCX.
fn navigation(opf: &Element, path: &str) -> (Option<String>, Option<String>) {
    let items = opf.descendants("item");
    let href = |item: Option<&&Element>| resolve(path, item?.attribute("href")?);
    let nav = items.iter().find(|item| {
        let properties = item.attribute("properties").unwrap_or_default();
        properties.split_whitespace().any(|p| p == "nav")
    });
    let ncx = items
        .iter()
        .find(|item| item.attribute("media-type") == Some(NCX_MEDIA_TYPE));
    (href(nav), href(ncx))
}

/// The chapters of the spine of `opf`, at `path`, with their layout; failing
/// as soon as their paths add up past `max_path_bytes`.
pub(super) fn spine_chapters(
    opf: &Element,
    path: &str,
    max_path_bytes: usize,
) -> Result<Vec<SpineChapter>, ReadError> {
    let mut manifest = Manifest::new(&opf.descendants("item"), path);
    let book = book_layout(opf);
    let itemrefs = opf.descendants("itemref");
    let chapters = itemrefs.iter().filter_map(|itemref| {
        let chapter_path = manifest.chapter_path(itemref.attribute("idref")?)?;
        Some(SpineChapter {
            path: chapter_path.to_string(),
            layout: itemref_layout(itemref).unwrap_or(book),
            page: None,
        })
    });
    within_path_bytes(chapters, max_path_bytes)
}

/// Collects `chapters`, stopping at the one that takes their paths past
/// `max_path_bytes`.
fn within_path_bytes(
    chapters: impl Iterator<Item = SpineChapter>,
    max_path_bytes: usize,
) -> Result<Vec<SpineChapter>, ReadError> {
    let mut left = max_path_bytes;
    let counted = chapters.map(|chapter| {
        left = left
            .checked_sub(chapter.path.len())
            .ok_or_else(spine_too_long)?;
        Ok(chapter)
    });
    counted.collect()
}

fn spine_too_long() -> ReadError {
    log::warn!("the paths of the spine are too long");
    ReadError::Failed("spine paths too long".into())
}

/// `href`, relative to the file at `base`, as a path in the package: the
/// `%` escapes decoded and the `.` and `..` segments applied. An absolute
/// path, a scheme (`http:`) or a path above the root is not in the package.
pub fn resolve(base: &str, href: &str) -> Option<String> {
    let href = percent_decode_str(href).decode_utf8_lossy();
    if href.starts_with('/') || has_scheme(&href) {
        return None;
    }
    let mut segments: Vec<&str> = folder_segments(base).collect();
    for segment in href.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            name => segments.push(name),
        }
    }
    Some(segments.join("/"))
}

/// The segments of the folder of the file at `base`, without the empty ones.
pub(super) fn folder_segments(base: &str) -> impl Iterator<Item = &str> {
    let folder = base.rsplit_once('/').map_or("", |(folder, _)| folder);
    folder.split('/').filter(|s| !s.is_empty())
}

/// `href` starts with a URL scheme (`http:`, `data:`...).
fn has_scheme(href: &str) -> bool {
    let Some((scheme, _)) = href.split_once(':') else {
        return false;
    };
    scheme
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        && !scheme.is_empty()
}

/// The path of the OPF in the package, from `META-INF/container.xml`.
pub fn opf_path(package: &mut Package) -> Result<String, ReadError> {
    let container = package_part(package, "META-INF/container.xml")?;
    let rootfiles = container.descendants("rootfile");
    let is_opf = |r: &&Element| r.attribute("media-type") == Some(OPF_MEDIA_TYPE);
    let rootfile = rootfiles.into_iter().find(is_opf);
    let path = rootfile.and_then(|r| r.attribute("full-path"));
    path.map(str::to_string)
        .ok_or_else(|| ReadError::Failed("no OPF in the container".into()))
}

const OPF_MEDIA_TYPE: &str = "application/oebps-package+xml";
const NCX_MEDIA_TYPE: &str = "application/x-dtbncx+xml";

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::epub::test_books::{Book, Chapter, epub, xhtml};
    use crate::readers::test_docx::zip_of;

    #[test]
    fn container_gives_the_opf_path() {
        let bytes = epub(&Book {
            chapters: vec![xhtml("cap1.xhtml", "Um", "<p>a</p>")],
            ..Book::default()
        });
        let mut package = Package::open(&bytes).unwrap();

        assert_eq!(opf_path(&mut package).unwrap(), "OEBPS/content.opf");
    }

    #[test]
    fn missing_container_is_read_failed() {
        let bytes = crate::readers::test_docx::zip_of(&[("mimetype", b"application/epub+zip")]);
        let mut package = Package::open(&bytes).unwrap();

        assert!(matches!(opf_path(&mut package), Err(ReadError::Failed(_))));
    }

    fn paths_of(opf: &Opf) -> Vec<&str> {
        opf.chapters.iter().map(|c| c.path.as_str()).collect()
    }

    /// The OPF of `bytes`, read through its container.
    pub(crate) fn opf_of(bytes: &[u8]) -> Result<Opf, ReadError> {
        let mut package = Package::open(bytes)?;
        let path = opf_path(&mut package)?;
        read_opf(&mut package, &path)
    }

    #[test]
    fn spine_lists_chapters_in_order_with_non_linear_items() {
        let notes = Chapter {
            itemref: r#"linear="no""#,
            ..xhtml("Text/notas.xhtml", "Notas", "")
        };
        let chapters = vec![
            xhtml("Text/um.xhtml", "Um", ""),
            notes,
            xhtml("Text/dois.xhtml", "Dois", ""),
        ];

        let opf = opf_of(&epub(&Book {
            chapters,
            ..Book::default()
        }))
        .unwrap();

        let paths = [
            "OEBPS/Text/um.xhtml",
            "OEBPS/Text/notas.xhtml",
            "OEBPS/Text/dois.xhtml",
        ];
        assert_eq!(paths_of(&opf), paths);
    }

    #[test]
    fn a_repeated_id_in_the_manifest_keeps_the_first_item() {
        let item =
            |href| format!(r#"<item id="a" href="{href}" media-type="application/xhtml+xml"/>"#);
        let manifest = item("first.xhtml") + &item("second.xhtml");
        let opf = format!(
            r#"<package><manifest>{manifest}</manifest><spine><itemref idref="a"/></spine></package>"#
        );
        let bytes = zip_of(&[("content.opf", opf.as_bytes())]);

        let opf = read_opf(&mut Package::open(&bytes).unwrap(), "content.opf").unwrap();

        let paths: Vec<_> = opf.chapters.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(paths, ["first.xhtml"]);
    }

    #[test]
    fn spine_item_follows_its_fallback_to_xhtml() {
        let pdf = Chapter {
            media_type: "application/pdf",
            item: r#"fallback="alt""#,
            ..xhtml("Text/anexo.pdf", "", "")
        };
        let items =
            r#"<item id="alt" href="Text/anexo.xhtml" media-type="application/xhtml+xml"/>"#;
        let book = Book {
            chapters: vec![pdf],
            items,
            ..Book::default()
        };
        let bytes = epub(&book);

        let opf = opf_of(&bytes).unwrap();

        assert_eq!(paths_of(&opf), ["OEBPS/Text/anexo.xhtml"]);
    }

    #[test]
    fn spine_without_chapters_is_read_failed() {
        let image = Chapter {
            media_type: "image/png",
            ..xhtml("capa.png", "", "")
        };

        let result = opf_of(&epub(&Book {
            chapters: vec![image],
            ..Book::default()
        }));

        assert!(matches!(result, Err(ReadError::Failed(_))));
    }

    #[test]
    fn href_is_resolved_relative_to_its_file_with_percent_escapes() {
        let path = resolve("OEBPS/Text/cap1.xhtml", "../Images/a%20b.jpg");

        assert_eq!(path.as_deref(), Some("OEBPS/Images/a b.jpg"));
    }

    #[test]
    fn href_escaping_the_package_is_not_a_resource() {
        let base = "OEBPS/Text/cap1.xhtml";

        let paths =
            ["../../../x.css", "/etc/passwd", "http://exemplo.com/a.css"].map(|h| resolve(base, h));

        assert_eq!(paths, [None, None, None]);
    }
}
