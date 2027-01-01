//! The limit on the nodes of the parts of a package (spec 14, "Limites").

use super::metadata::read_epub_metadata;
use super::package::{MAX_PACKAGE_NODES, MAX_SPINE_PATH_BYTES, opf_path, read_opf, spine_chapters};
use super::test_books::{Book, Chapter, epub, fixed_page, xhtml};
use super::toc::read_toc;
use crate::readers::test_docx::zip_of;
use crate::readers::{Package, ReadError};

fn refused<T>() -> Result<T, ReadError> {
    Err(ReadError::Failed("too many XML nodes".into()))
}

/// The part `xml` read with at most `max_nodes` nodes.
fn read_within(xml: &str, max_nodes: usize) -> Result<String, ReadError> {
    let bytes = zip_of(&[("part.xml", xml.as_bytes())]);
    let mut package = Package::open(&bytes)?;
    let root = package.xml_within("part.xml", max_nodes)?;
    Ok(root.name)
}

/// As many empty elements as a whole part may hold nodes.
fn too_many() -> String {
    "<a/>".repeat(MAX_PACKAGE_NODES)
}

fn metadata_of_a_book_with_a_huge_opf() -> Result<(), ReadError> {
    let metadata = too_many();
    let bytes = epub(&Book {
        chapters: vec![xhtml("um.xhtml", "Um", "")],
        metadata: &metadata,
        ..Book::default()
    });
    read_epub_metadata(&bytes).map(|_| ())
}

fn opf_path_with_a_huge_container() -> Result<String, ReadError> {
    let container = format!("<container>{}</container>", too_many());
    let bytes = zip_of(&[("META-INF/container.xml", container.as_bytes())]);
    opf_path(&mut Package::open(&bytes)?)
}

/// The labels of the table of contents of the book whose only extra file is
/// `part`, listed by `item`.
fn toc_labels(item: &str, spine: &str, part: (&str, String)) -> Vec<String> {
    let bytes = epub(&Book {
        chapters: vec![xhtml("um.xhtml", "Título do capítulo", "")],
        items: item,
        spine,
        files: vec![(part.0, part.1.into_bytes())],
        ..Book::default()
    });
    let mut package = Package::open(&bytes).unwrap();
    let opf = read_opf(&mut package, "OEBPS/content.opf").unwrap();
    let toc = read_toc(&mut package, &opf);
    toc.into_iter().map(|entry| entry.label).collect()
}

fn toc_labels_of_an_ncx(padding: &str) -> Vec<String> {
    let item = r#"<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#;
    let point =
        r#"<navPoint><navLabel><text>Do NCX</text></navLabel><content src="um.xhtml"/></navPoint>"#;
    let ncx = format!("<ncx><navMap>{point}</navMap>{padding}</ncx>");
    toc_labels(item, r#"toc="ncx""#, ("OEBPS/toc.ncx", ncx))
}

fn toc_labels_of_a_nav(padding: &str) -> Vec<String> {
    let item =
        r#"<item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/>"#;
    let list = r#"<ol><li><a href="um.xhtml">Da navegação</a></li></ol>"#;
    let nav = format!(r#"<html><nav type="toc">{list}</nav>{padding}</html>"#);
    toc_labels(item, "", ("OEBPS/nav.xhtml", nav))
}

/// Whether the font `encryption.xml` lists is taken as obfuscated.
fn lists_the_font(padding: &str) -> bool {
    let data = r#"<EncryptedData><EncryptionMethod Algorithm="alg"/><CipherData><CipherReference URI="OEBPS/f.otf"/></CipherData></EncryptedData>"#;
    let encryption = format!("<encryption>{data}{padding}</encryption>");
    let bytes = epub(&Book {
        chapters: vec![xhtml("um.xhtml", "Um", "")],
        files: vec![("META-INF/encryption.xml", encryption.into_bytes())],
        ..Book::default()
    });
    let mut package = Package::open(&bytes).unwrap();
    let opf = read_opf(&mut package, "OEBPS/content.opf").unwrap();
    format!("{:?}", opf.fonts).contains("OEBPS/f.otf")
}

#[test]
fn an_epub_package_with_too_many_elements_is_refused() {
    assert_eq!(read_within("<a><b/><b/></a>", 3), Ok("a".into()));
    assert_eq!(read_within("<a><b/><b/></a>", 2), refused());
    assert_eq!(read_within(r#"<a x="1" y="2"/>"#, 2), refused());
    assert_eq!(read_within("<a>t<b/></a>", 2), refused());
    assert_eq!(metadata_of_a_book_with_a_huge_opf(), refused());
    assert_eq!(opf_path_with_a_huge_container(), refused());
}

/// Past the limit, these are left aside, as when they cannot be read.
#[test]
fn package_parts_past_the_limit_are_left_aside() {
    assert_eq!(toc_labels_of_an_ncx(""), ["Do NCX"]);
    assert_eq!(toc_labels_of_an_ncx(&too_many()), ["Título do capítulo"]);
    assert_eq!(toc_labels_of_a_nav(""), ["Da navegação"]);
    assert_eq!(toc_labels_of_a_nav(&too_many()), ["Título do capítulo"]);
    assert!(lists_the_font(""));
    assert!(!lists_the_font(&too_many()));
}

/// A book far above any real one: `items` manifest items besides its
/// chapter and an NCX with `points` entries.
fn large_book(items: usize, points: usize) -> Vec<u8> {
    let images: String = (0..items)
        .map(|i| format!("\n    <item id=\"img{i}\" href=\"i/{i}.png\" media-type=\"image/png\"/>"))
        .collect();
    let ncx_item = r#"<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#;
    let entries: String = (0..points)
        .map(|i| format!("\n    <navPoint id=\"p{i}\" playOrder=\"{i}\">\n      <navLabel><text>C {i}</text></navLabel>\n      <content src=\"um.xhtml#s{i}\"/>\n    </navPoint>"))
        .collect();
    let ncx = format!("<ncx><navMap>{entries}</navMap></ncx>");
    epub(&Book {
        chapters: vec![xhtml("um.xhtml", "Um", "")],
        items: &format!("{ncx_item}{images}"),
        spine: r#"toc="ncx""#,
        files: vec![("OEBPS/toc.ncx", ncx.into_bytes())],
        ..Book::default()
    })
}

#[test]
fn a_large_epub_package_is_still_read() {
    let bytes = large_book(20_000, 10_000);
    let mut package = Package::open(&bytes).unwrap();

    let opf = read_opf(&mut package, "OEBPS/content.opf").unwrap();
    let toc = read_toc(&mut package, &opf);

    assert_eq!(toc.len(), 10_000);
    assert_eq!(toc[9_999].label, "C 9999");
    let metadata = read_epub_metadata(&bytes).unwrap();
    assert_eq!(metadata.extra["chapters"], 1);
}

/// `chapter` with `padding` at the end of its body.
fn padded<'a>(chapter: Chapter<'a>, padding: &str) -> Chapter<'a> {
    let content = chapter
        .content
        .replace("</body>", &format!("{padding}</body>"));
    Chapter { content, ..chapter }
}

/// A fixed XHTML page and an SVG one, both past the node limit.
fn large_pages() -> [Chapter<'static>; 2] {
    let page = padded(fixed_page("p1.xhtml", 600, 800), &too_many());
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 1600">"#;
    let drawing = Chapter {
        media_type: "image/svg+xml",
        content: format!("{svg}{}</svg>", too_many()),
        ..xhtml("p2.svg", "", "")
    };
    [page, drawing]
}

#[test]
fn a_fixed_page_past_the_node_limit_keeps_its_size() {
    let [page, drawing] = large_pages();
    let broken = padded(fixed_page("p4.xhtml", 600, 800), "</x>");
    let bytes = epub(&Book {
        chapters: vec![page, drawing, fixed_page("p3.xhtml", 300, 400), broken],
        metadata: r#"<meta property="rendition:layout">pre-paginated</meta>"#,
        ..Book::default()
    });
    let mut package = Package::open(&bytes).unwrap();

    let opf = read_opf(&mut package, "OEBPS/content.opf").unwrap();

    let pages: Vec<_> = opf.chapters.iter().map(|c| c.page).collect();
    // The last one is broken before the limit: still not read.
    let sizes = [Some((600, 800)), Some((1200, 1600)), Some((300, 400)), None];
    assert_eq!(pages, sizes);
}

#[test]
fn a_chapter_past_the_node_limit_keeps_its_title() {
    let large = padded(xhtml("um.xhtml", "Grande", ""), &too_many());
    let late = Chapter {
        content: format!(
            "<html><body>{}<title>Tarde</title></body></html>",
            too_many()
        ),
        ..xhtml("dois.xhtml", "", "")
    };
    let bytes = epub(&Book {
        chapters: vec![large, late, xhtml("tres.xhtml", "Três", "")],
        ..Book::default()
    });
    let mut package = Package::open(&bytes).unwrap();
    let opf = read_opf(&mut package, "OEBPS/content.opf").unwrap();

    let toc = read_toc(&mut package, &opf);

    // "Tarde" sits past the limit: the reading stopped before it.
    let labels: Vec<_> = toc.iter().map(|entry| entry.label.as_str()).collect();
    assert_eq!(labels, ["Grande", "", "Três"]);
}

/// The chapter paths of a spine listing `href` `times` times, within
/// `max_path_bytes`.
fn spine_paths(href: &str, times: usize, max_path_bytes: usize) -> Result<Vec<String>, ReadError> {
    let item = format!(r#"<item id="c" href="{href}" media-type="application/xhtml+xml"/>"#);
    let itemrefs = r#"<itemref idref="c"/>"#.repeat(times);
    let opf = format!("<package><manifest>{item}</manifest><spine>{itemrefs}</spine></package>");
    let bytes = zip_of(&[("content.opf", opf.as_bytes())]);
    let opf = Package::open(&bytes)?.xml("content.opf")?;
    let chapters = spine_chapters(&opf, "OEBPS/content.opf", max_path_bytes)?;
    Ok(chapters.into_iter().map(|chapter| chapter.path).collect())
}

#[test]
fn a_spine_whose_paths_add_up_past_the_limit_is_refused() {
    let too_long = || Err(ReadError::Failed("spine paths too long".into()));
    let paths = vec!["OEBPS/um.xhtml".to_string(); 2];
    assert_eq!(spine_paths("um.xhtml", 2, 28), Ok(paths));
    assert_eq!(spine_paths("um.xhtml", 2, 27), too_long());
    let long = "a".repeat(MAX_SPINE_PATH_BYTES / 16);
    let read = spine_paths(&long, 16, MAX_SPINE_PATH_BYTES).map(|paths| paths.len());
    assert_eq!(read, Err(ReadError::Failed("spine paths too long".into())));
}
