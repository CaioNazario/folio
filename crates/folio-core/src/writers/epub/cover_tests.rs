//! Tests of the cover of a written EPUB.

use std::io::{Cursor, Read};

use super::tests::{book, chapter, paragraph};
use super::*;

/// The package document and the cover file of a book written with `cover`.
fn written_with(cover: Option<Vec<u8>>) -> (String, Option<Vec<u8>>) {
    let book = book(vec![chapter("Um", vec![paragraph("Texto.")])]);
    let mut out = Cursor::new(Vec::new());
    write_covered_epub(book, Contents::default(), Vec::new(), cover, &mut out).unwrap();
    let mut archive = zip::ZipArchive::new(out).unwrap();
    let mut package = String::new();
    let mut entry = archive.by_name("EPUB/package.opf").unwrap();
    entry.read_to_string(&mut package).unwrap();
    drop(entry);
    let image = archive
        .by_name("EPUB/images/cover.jpg")
        .ok()
        .map(|mut entry| {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            bytes
        });
    (package, image)
}

#[test]
fn write_epub_declares_the_cover_in_both_ways() {
    let (package, image) = written_with(Some(b"jpeg".to_vec()));

    let item = concat!(
        r#"<item id="item-0" href="images/cover.jpg" "#,
        r#"media-type="image/jpeg" properties="cover-image"/>"#,
    );
    assert!(package.contains(item), "{package}");
    let meta = r#"<meta name="cover" content="item-0"/></metadata>"#;
    assert!(package.contains(meta), "{package}");
    assert_eq!(image.as_deref(), Some(&b"jpeg"[..]));
}

#[test]
fn write_epub_without_a_cover_declares_none() {
    let (package, image) = written_with(None);

    assert!(!package.contains("cover"), "{package}");
    assert_eq!(image, None);
}
