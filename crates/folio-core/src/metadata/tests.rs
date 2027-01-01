//! Tests of the metadata of documents.

use super::*;
use crate::documents::test_docs::write_doc;
use crate::readers::test_docx::{core, docx_with, zip_of};
use crate::readers::test_pdf::{pdf_with_info, text};
use crate::workspace::test_env::TestEnv;

fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, path, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

const FRONT_MATTER: &[u8] = b"---\ntitle: Tese\nauthor: Ana\ntags: [fisica, notas]\n---\n\nCorpo\n";

fn cached_title(workspace: &Workspace, id: Uuid) -> Option<String> {
    let sql = "SELECT title FROM document_metadata WHERE document_id = ?1";
    workspace
        .conn()
        .query_row(sql, [id.to_string()], |row| row.get(0))
        .unwrap()
}

#[test]
fn md_metadata_is_extracted_and_cached_on_first_request() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let doc = indexed(&workspace, "Tese.md", FRONT_MATTER);

    let metadata = workspace.document_metadata(doc).unwrap().unwrap();

    assert_eq!(
        (metadata.title.as_deref(), metadata.author.as_deref()),
        (Some("Tese"), Some("Ana"))
    );
    assert_eq!(metadata.keywords, ["fisica", "notas"]);
    assert_eq!(cached_title(&workspace, doc).as_deref(), Some("Tese"));
}

#[test]
fn cached_metadata_is_reused_while_file_is_unchanged() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let doc = indexed(&workspace, "Tese.md", FRONT_MATTER);
    workspace.document_metadata(doc).unwrap();
    // Same size and mtime, different title: only the cache knows "Tese".
    let same_size = String::from_utf8(FRONT_MATTER.to_vec())
        .unwrap()
        .replace("Tese", "Tema");
    write_doc(&workspace, "Tese.md", same_size.as_bytes());

    let metadata = workspace.document_metadata(doc).unwrap().unwrap();

    assert_eq!(metadata.title.as_deref(), Some("Tese"));
}

#[test]
fn metadata_is_extracted_again_when_file_changed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let doc = indexed(&workspace, "Tese.md", FRONT_MATTER);
    workspace.document_metadata(doc).unwrap();
    write_doc(&workspace, "Tese.md", b"---\ntitle: Nova tese\n---\n");

    let metadata = workspace.document_metadata(doc).unwrap().unwrap();

    assert_eq!(metadata.title.as_deref(), Some("Nova tese"));
    assert_eq!(cached_title(&workspace, doc).as_deref(), Some("Nova tese"));
}

#[test]
fn docx_metadata_is_extracted_and_cached_on_first_request() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let core = core("<dc:title>Contrato</dc:title><dc:creator>Ana</dc:creator>");
    let docx = docx_with("", &[("docProps/core.xml", core.as_bytes())]);
    let doc = indexed(&workspace, "Contrato.docx", &docx);

    let metadata = workspace.document_metadata(doc).unwrap().unwrap();

    assert_eq!(
        (metadata.title.as_deref(), metadata.author.as_deref()),
        (Some("Contrato"), Some("Ana"))
    );
    assert_eq!(cached_title(&workspace, doc).as_deref(), Some("Contrato"));
}

#[test]
fn rtf_metadata_is_extracted_and_cached() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let rtf = br"{\rtf1{\info{\title Carta}{\author Ana}}Ol\'e1}";
    let doc = indexed(&workspace, "Carta.rtf", rtf);

    let metadata = workspace.document_metadata(doc).unwrap().unwrap();

    assert_eq!(
        (metadata.title.as_deref(), metadata.author.as_deref()),
        (Some("Carta"), Some("Ana"))
    );
    assert_eq!(cached_title(&workspace, doc).as_deref(), Some("Carta"));
}

#[test]
fn odt_metadata_is_extracted_and_cached() {
    use crate::readers::test_odt::{meta_xml, odt_with};
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let meta = meta_xml(
        r#"<dc:title>Carta</dc:title><meta:initial-creator>Ana</meta:initial-creator>
        <meta:document-statistic meta:page-count="3"/>"#,
    );
    let odt = odt_with("<text:p>oi</text:p>", "", &[("meta.xml", meta.as_bytes())]);
    let doc = indexed(&workspace, "Carta.odt", &odt);

    let metadata = workspace.document_metadata(doc).unwrap().unwrap();

    assert_eq!(
        (
            metadata.title.as_deref(),
            metadata.author.as_deref(),
            metadata.pages
        ),
        (Some("Carta"), Some("Ana"), Some(3))
    );
    assert_eq!(cached_title(&workspace, doc).as_deref(), Some("Carta"));
}

#[test]
fn protected_odt_metadata_is_not_extracted() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let manifest = r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:full-path="content.xml"><manifest:encryption-data manifest:checksum="x"/></manifest:file-entry></manifest:manifest>"#;
    let odt = crate::readers::test_odt::odt_with(
        "<text:p>oi</text:p>",
        "",
        &[("META-INF/manifest.xml", manifest.as_bytes())],
    );
    let doc = indexed(&workspace, "Cofre.odt", &odt);

    assert_eq!(workspace.document_metadata(doc).unwrap(), None);
}

#[test]
fn pdf_metadata_is_extracted_and_cached_on_first_request() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let pages = [vec![text("Corpo.", 72.0, 700.0)]];
    let pdf = pdf_with_info(&pages, "/Title (Ata) /Author (Ana)");
    let doc = indexed(&workspace, "Ata.pdf", &pdf);

    let metadata = workspace.document_metadata(doc).unwrap().unwrap();

    assert_eq!(
        (metadata.title.as_deref(), metadata.pages),
        (Some("Ata"), Some(1))
    );
    assert_eq!(cached_title(&workspace, doc).as_deref(), Some("Ata"));
}

#[test]
fn rtf_metadata_of_unreadable_header_is_read_failed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let rtf = br"{\rtf1{\info{\title T}{\*\foo\bin99 }}";
    let doc = indexed(&workspace, "Quebrado.rtf", rtf);

    let result = workspace.document_metadata(doc);

    assert!(matches!(result, Err(Error::ReadFailed(id)) if id == doc));
}

#[test]
fn docx_with_broken_content_fails_with_read_failed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    // A ZIP with `word/document.xml` passes the signature check.
    let broken = zip_of(&[("word/document.xml", b"<w:document><w:body>".as_slice())]);
    let doc = indexed(&workspace, "Quebrado.docx", &broken);

    let result = workspace.document_metadata(doc);

    assert!(matches!(result, Err(Error::ReadFailed(id)) if id == doc));
}

#[test]
fn txt_document_has_empty_metadata() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let doc = indexed(&workspace, "Tese.txt", FRONT_MATTER);

    let metadata = workspace.document_metadata(doc).unwrap();

    assert_eq!(metadata, Some(Metadata::default()));
}

/// A DOCX in the Office encrypted container, as Word saves it with a
/// password.
fn encrypted_docx() -> Vec<u8> {
    let mut compound = cfb::CompoundFile::create(std::io::Cursor::new(Vec::new())).unwrap();
    for name in ["EncryptionInfo", "EncryptedPackage"] {
        compound.create_stream(name).unwrap();
    }
    compound.flush().unwrap();
    compound.into_inner().into_inner()
}

#[test]
fn protected_document_has_no_metadata_extracted() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let doc = indexed(&workspace, "Contrato.docx", &encrypted_docx());

    let metadata = workspace.document_metadata(doc).unwrap();

    assert_eq!(metadata, None);
}

#[test]
fn metadata_of_invalid_document_fails_with_invalid_document() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let binary = indexed(&workspace, "Imagem.md", b"\0\0PNG");

    let result = workspace.document_metadata(binary);

    assert!(matches!(result, Err(Error::InvalidDocument(id)) if id == binary));
}

#[test]
fn cached_metadata_without_the_language_field_is_read_again() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let core = core("<dc:language>pt-BR</dc:language>");
    let parts: [(&str, &[u8]); 1] = [("docProps/core.xml", core.as_bytes())];
    let doc = indexed(&workspace, "Contrato.docx", &docx_with("", &parts));
    workspace.document_metadata(doc).unwrap();
    // As stored before the language was extracted.
    workspace
        .conn()
        .execute("UPDATE document_metadata SET extra = '{}'", [])
        .unwrap();

    let metadata = workspace.document_metadata(doc).unwrap().unwrap();

    assert_eq!(metadata.extra.get("language"), Some(&"pt-BR".into()));
}

#[test]
fn recomputing_after_clearing_cache_gives_same_metadata() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let doc = indexed(&workspace, "Tese.md", FRONT_MATTER);
    let first = workspace.document_metadata(doc).unwrap();
    workspace
        .conn()
        .execute("DELETE FROM document_metadata", [])
        .unwrap();

    let again = workspace.document_metadata(doc).unwrap();

    assert_eq!(again, first);
}

#[test]
fn metadata_of_a_file_above_the_limit_is_empty() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Tese.md");
    std::fs::write(&path, FRONT_MATTER).unwrap();
    let limit = FRONT_MATTER.len() as u64 - 1;

    let metadata = read_metadata(&path, Format::Md, Uuid::nil(), limit).unwrap();

    assert_eq!(metadata, Metadata::default());
}

#[test]
fn docx_inflating_past_the_limit_fails_with_read_failed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Bomba.docx");
    let zeros = vec![0u8; 1 << 20];
    let docx = docx_with("", &[("word/media/zeros.bin", zeros.as_slice())]);
    std::fs::write(&path, &docx).unwrap();
    let limit = 64 * 1024;
    assert!(
        (docx.len() as u64) < limit,
        "the file itself is under the limit"
    );

    let result = read_metadata(&path, Format::Docx, Uuid::nil(), limit);

    assert!(matches!(result, Err(Error::ReadFailed(_))));
}

#[test]
fn ods_inflating_past_the_limit_has_metadata_read_failed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Bomba.ods");
    let mut content = b"<office:document-content>".to_vec();
    content.resize(1 << 20, b' ');
    let mimetype = b"application/vnd.oasis.opendocument.spreadsheet".as_slice();
    let ods = crate::sheets::test_books::with_part(
        &zip_of(&[("mimetype", mimetype)]),
        "content.xml",
        &content,
    );
    std::fs::write(&path, &ods).unwrap();
    let limit = 64 * 1024;
    assert!(
        (ods.len() as u64) < limit,
        "the file itself is under the limit"
    );

    let result = read_metadata(&path, Format::Ods, Uuid::nil(), limit);

    assert!(matches!(result, Err(Error::ReadFailed(_))));
}

#[test]
fn odt_metadata_of_inflating_package_is_read_failed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Bomba.odt");
    let mut content = b"<office:document-content>".to_vec();
    content.resize(1 << 20, b' ');
    let mimetype = b"application/vnd.oasis.opendocument.text".as_slice();
    let odt = zip_of(&[("mimetype", mimetype), ("content.xml", &content)]);
    std::fs::write(&path, &odt).unwrap();
    let limit = 64 * 1024;
    assert!(
        (odt.len() as u64) < limit,
        "the file itself is under the limit"
    );

    let result = read_metadata(&path, Format::Odt, Uuid::nil(), limit);

    assert!(matches!(result, Err(Error::ReadFailed(_))));
}

#[test]
fn new_formats_have_empty_metadata() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let png = indexed(&workspace, "Foto.png", b"\x89PNG\r\n\x1a\n");

    let metadata = workspace.document_metadata(png).unwrap();

    assert_eq!(metadata, Some(Metadata::default()));
}

#[test]
fn csv_metadata_has_columns_separator_encoding_and_header() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let csv = indexed(&workspace, "Dados.csv", b"name;city\nAna;Rio\n");

    let metadata = workspace.document_metadata(csv).unwrap().unwrap();

    assert_eq!(metadata.pages, None);
    assert_eq!(
        serde_json::Value::Object(metadata.extra),
        serde_json::json!({
            "columns": 2,
            "separator": "Semicolon",
            "encoding": "Utf8",
            "header": true,
        })
    );
}

#[test]
fn formats_without_extractor_have_empty_metadata_that_is_not_cached() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let docs = [indexed(&workspace, "Notas.txt", b"Ol\xc3\xa1")];

    for doc in docs {
        let metadata = workspace.document_metadata(doc).unwrap();

        assert_eq!(metadata, Some(Metadata::default()));
        assert_eq!(cached_rows(&workspace, doc), 0);
    }
}

fn cached_rows(workspace: &Workspace, id: Uuid) -> u32 {
    let sql = "SELECT COUNT(*) FROM document_metadata WHERE document_id = ?1";
    workspace
        .conn()
        .query_row(sql, [id.to_string()], |row| row.get(0))
        .unwrap()
}

#[test]
fn rows_counted_during_the_extraction_are_kept() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let doc = indexed(&workspace, "Notas.csv", b"a,b\n1,2\n");
    let path = workspace.root().join("Notas.csv");
    let facts = FileFacts::read(&path).unwrap();

    let extracted = read_metadata(&path, Format::Csv, doc, MAX_DOCUMENT_BYTES).unwrap();
    workspace.record_table_rows(doc, &facts, 1).unwrap();
    let kept = workspace.keep_extraction(doc, &facts, extracted).unwrap();

    let cached = workspace.document_metadata(doc).unwrap().unwrap();
    let rows = [kept.extra.get("rows"), cached.extra.get("rows")];
    assert_eq!(rows, [Some(&1.into()); 2]);
}

#[test]
fn epub_metadata_of_inflating_package_is_read_failed() {
    use crate::epub::test_books::{Book, epub, xhtml};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Bomba.epub");
    let book = epub(&Book {
        chapters: vec![xhtml("um.xhtml", "Um", "")],
        files: vec![("OEBPS/filler.bin", vec![b' '; 1 << 20])],
        ..Book::default()
    });
    std::fs::write(&path, &book).unwrap();
    let limit = 64 * 1024;
    assert!(
        (book.len() as u64) < limit,
        "the file itself is under the limit"
    );

    let result = read_metadata(&path, Format::Epub, Uuid::nil(), limit);

    assert!(matches!(result, Err(Error::ReadFailed(_))), "{result:?}");
}
