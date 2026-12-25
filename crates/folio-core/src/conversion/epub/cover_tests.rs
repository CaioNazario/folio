//! Tests of the cover of a PDF converted to EPUB.

use std::io::Read;

use image::ImageFormat;

use crate::documents::Format;
use crate::documents::test_docs::write_doc;
use crate::readers::test_pdf::{pdf, pdf_with_page_sizes, text};
use crate::workspace::test_env::TestEnv;

/// The `name` file of the book converted from the PDF `bytes`, when it has it.
fn converted_entry(bytes: &[u8], name: &str) -> Option<Vec<u8>> {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let path = write_doc(&workspace, "Aula.pdf", bytes);
    let original = workspace.index_file(&path).unwrap().unwrap().id;
    workspace.convert(original, Format::Epub, None).unwrap();
    let file = std::fs::File::open(workspace.root().join("Aula.epub")).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut entry = archive.by_name(name).ok()?;
    let mut content = Vec::new();
    entry.read_to_end(&mut content).unwrap();
    Some(content)
}

#[test]
fn epub_of_a_pdf_has_its_first_page_as_cover() {
    let bytes = pdf(&[vec![text("Capa", 72.0, 700.0)]]);

    let cover = converted_entry(&bytes, "EPUB/images/cover.jpg").expect("a cover");

    let decoded = image::load_from_memory_with_format(&cover, ImageFormat::Jpeg).unwrap();
    // The page is 612 × 792 points: 1600 × 612 ÷ 792 pixels wide.
    assert_eq!((decoded.height(), decoded.width()), (1600, 1236));
}

#[test]
fn conversion_without_a_drawable_cover_still_makes_the_book() {
    // So wide that the side limit leaves it less than one pixel high.
    let bytes = pdf_with_page_sizes(&[(100_000.0, 1.0)]);

    let package = converted_entry(&bytes, "EPUB/package.opf").expect("a book");

    assert!(!String::from_utf8(package).unwrap().contains("cover"));
}
