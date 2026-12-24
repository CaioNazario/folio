//! Tests of the conversion of a PDF to EPUB by id.

use std::io::Read;

use sha1::{Digest, Sha1};
use uuid::Uuid;

use crate::Error;
use crate::conversion::Stage;
use crate::conversion::tests::cancelling_at;
use crate::documents::Format;
use crate::documents::test_docs::write_doc;
use crate::readers::test_pdf::{Writer, content, pdf, text};
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, path, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

fn page(words: &str) -> Vec<u8> {
    pdf(&[vec![text(words, 72.0, 700.0)]])
}

#[test]
fn convert_pdf_to_epub_publishes_a_book_folio_opens() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let original = indexed(&workspace, "Aula.pdf", &page("Primeira"));

    let derivative = workspace.convert(original, Format::Epub, None).unwrap();

    assert_eq!(derivative.path.file_name(), "Aula.epub");
    let book = workspace.open_epub(derivative.id).unwrap();
    assert_eq!(book.chapters.len(), 1);
    let chapter = workspace.epub_chapter(derivative.id, 1).unwrap();
    assert!(chapter.html.contains("Primeira"), "{}", chapter.html);
}

fn package_of(workspace: &Workspace, path: &str) -> String {
    let file = std::fs::File::open(workspace.root().join(path)).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut package = archive.by_name("EPUB/package.opf").unwrap();
    let mut xml = String::new();
    package.read_to_string(&mut xml).unwrap();
    xml
}

#[test]
fn the_same_pdf_gives_the_same_identifier() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let bytes = page("Primeira");
    let original = indexed(&workspace, "Aula.pdf", &bytes);

    workspace.convert(original, Format::Epub, None).unwrap();
    workspace.convert(original, Format::Epub, None).unwrap();

    let hash: [u8; 20] = Sha1::digest(&bytes).into();
    let half = hash[..16].try_into().unwrap();
    let id = uuid::Builder::from_sha1_bytes(half).into_uuid();
    let expected = format!("urn:uuid:{id}<");
    for path in ["Aula.epub", "Aula (1).epub"] {
        let package = package_of(&workspace, path);
        assert!(package.contains(&expected), "{package}");
    }
}

#[test]
fn cancelled_pdf_to_epub_leaves_nothing() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let original = indexed(&workspace, "Aula.pdf", &page("Primeira"));
    let control = cancelling_at(Stage::Writing);

    let result = workspace.convert_with(original, Format::Epub, None, &control);

    assert!(matches!(result, Err(Error::ConversionCancelled(id)) if id == original));
    assert!(!workspace.root().join("Aula.epub").exists());
    assert_eq!(std::fs::read_dir(workspace.tmp_dir()).unwrap().count(), 0);
}

/// A PDF of English prose whose catalog declares `language`.
fn declaring(language: &str) -> Vec<u8> {
    let mut writer = Writer::default();
    let words = "The text of the book is in the language that it was written in";
    let page = content(&[text(words, 72.0, 700.0)]);
    writer.document(&[page], "", "<< >>");
    let catalog = format!("<< /Type /Catalog /Pages 2 0 R /Lang ({language}) >>");
    writer.objects[0] = catalog.into_bytes();
    writer.finish()
}

/// The `dc:language` of the book converted from a PDF declaring `language`.
fn converted_language(language: &str) -> String {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let original = indexed(&workspace, "Aula.pdf", &declaring(language));
    workspace.convert(original, Format::Epub, None).unwrap();
    let package = package_of(&workspace, "Aula.epub");
    let (_, rest) = package.split_once("<dc:language>").unwrap();
    rest.split_once('<').unwrap().0.to_string()
}

#[test]
fn book_takes_the_language_the_pdf_declares() {
    assert_eq!(converted_language("de-CH-1996"), "de-CH-1996");
}

#[test]
fn book_ignores_a_declared_language_that_is_not_a_tag() {
    for declared in [
        "",
        "e",
        "english",
        "pt_BR",
        "pt-",
        "pt-abcdefghi",
        "p1",
        "pt-B R",
    ] {
        assert_eq!(converted_language(declared), "en", "{declared:?}");
    }
}
