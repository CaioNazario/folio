//! Acceptance tests of the formats of stage B (specs 04, 12, 14 and 15): how
//! XLSX, ODS, EPUB and RTF show up in the tree, search, favorites and recents,
//! which files are invalid or protected, and that a protected workbook never
//! leaves a decrypted copy behind.

use std::fs;
use std::path::Path;

use uuid::Uuid;

use crate::documents::test_docs::write_doc;
use crate::documents::{Document, Format};
use crate::epub::test_books::{Book, epub, xhtml};
use crate::readers::test_docx::zip_of;
use crate::search::SearchQuery;
use crate::sheets::test_books::{ods, ods_table, row, sheet, text, xlsx};
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

const PROTECTED_XLSX: &[u8] = include_bytes!("../../tests/fixtures/xlsx/protegido.xlsx");

fn indexed(workspace: &Workspace, name: &str, bytes: &[u8]) -> Document {
    let path = write_doc(workspace, name, bytes);
    workspace.index_file(&path).unwrap().unwrap()
}

fn workbook() -> Vec<u8> {
    xlsx(&[sheet("Plan1", &row(1, &[text("A1", "oi")]))])
}

fn sheet_ods() -> Vec<u8> {
    ods(&ods_table("Plan1", false, ""))
}

fn book() -> Vec<u8> {
    let chapters = vec![xhtml("um.xhtml", "Um", "<p>a</p>")];
    epub(&Book {
        chapters,
        ..Book::default()
    })
}

const RTF: &[u8] = br"{\rtf1\ansi Ola\par}";

fn valid_files() -> [(&'static str, Vec<u8>, Format); 4] {
    [
        ("Notas.xlsx", workbook(), Format::Xlsx),
        ("Dados.ods", sheet_ods(), Format::Ods),
        ("Livro.epub", book(), Format::Epub),
        ("Carta.rtf", RTF.to_vec(), Format::Rtf),
    ]
}

fn index_all(workspace: &Workspace) -> Vec<Uuid> {
    let files = valid_files();
    files
        .iter()
        .map(|(name, bytes, _)| indexed(workspace, name, bytes).id)
        .collect()
}

/// Asserts the document `name` of `format` shows up in the search filtered by it.
fn assert_found_by_format(workspace: &Workspace, name: &str, format: Format) {
    let query = SearchQuery {
        formats: vec![format],
        ..SearchQuery::default()
    };
    let found = workspace.search(&query).unwrap();
    let names: Vec<_> = found.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, [name]);
}

#[test]
fn new_formats_show_in_tree_search_favorites_and_recents() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    for id in index_all(&workspace) {
        workspace.add_favorite_document(id).unwrap();
        workspace.record_opened(id).unwrap();
    }
    let tree = workspace.documents_inside(None).unwrap();
    let favorites = workspace.favorites().unwrap();
    let recents = workspace.recent_documents(10).unwrap();

    for (name, _, format) in valid_files() {
        let in_tree = tree.iter().find(|d| d.name == name).unwrap();
        assert_eq!((in_tree.format, in_tree.valid), (format, true), "{name}");
        assert_found_by_format(&workspace, name, format);
        let favorite = favorites.iter().find(|f| f.name == name).unwrap();
        assert_eq!(favorite.format, Some(format), "{name}");
        let recent = recents.iter().find(|r| r.name == name).unwrap();
        assert_eq!((recent.format, recent.valid), (format, true), "{name}");
    }
}

#[test]
fn disguised_or_broken_new_formats_are_invalid_in_the_tree() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let docx_zip = zip_of(&[("word/document.xml", b"<w:document/>".as_slice())]);
    let other_mimetype = zip_of(&[("mimetype", b"text/plain".as_slice())]);
    let cases: [(&str, &[u8]); 5] = [
        ("Disfarce.xlsx", &docx_zip),
        ("Outro.ods", &other_mimetype),
        ("Outro.epub", &other_mimetype),
        ("NaoZip.epub", b"not a zip"),
        ("Texto.rtf", b"plain text"),
    ];

    for (name, bytes) in cases {
        let document = indexed(&workspace, name, bytes);
        assert!(!document.valid, "{name} should be invalid");
    }
}

/// An EPUB of one chapter holding the extra file `name`.
fn epub_with(name: &'static str, content: &[u8]) -> Vec<u8> {
    let chapters = vec![xhtml("um.xhtml", "Um", "<p>a</p>")];
    let files = vec![(name, content.to_vec())];
    epub(&Book {
        chapters,
        files,
        ..Book::default()
    })
}

/// The `(name, valid, protected)` of the EPUBs the search finds.
fn found_epubs(workspace: &Workspace) -> Vec<(String, bool, bool)> {
    let query = SearchQuery {
        formats: vec![Format::Epub],
        ..SearchQuery::default()
    };
    let found = workspace.search(&query).unwrap();
    found
        .into_iter()
        .map(|d| (d.name, d.valid, d.protected))
        .collect()
}

#[test]
fn drm_epub_stays_in_tree_and_search_as_protected_and_plain_epub_does_not() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(
        &workspace,
        "Loja.epub",
        &epub_with("META-INF/rights.xml", b"<rights/>"),
    );
    indexed(
        &workspace,
        "Lcp.epub",
        &epub_with("META-INF/license.lcpl", b"{}"),
    );
    indexed(&workspace, "Livre.epub", &book());

    let state = found_epubs(&workspace);

    let expected = [
        ("Lcp.epub", true, true),
        ("Livre.epub", true, false),
        ("Loja.epub", true, true),
    ];
    assert_eq!(state, expected.map(|(n, v, p)| (n.to_string(), v, p)));
}

#[test]
fn protected_xlsx_is_listed_as_protected() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    let xlsx = indexed(&workspace, "Protegida.xlsx", PROTECTED_XLSX);

    assert_eq!((xlsx.valid, xlsx.protected), (true, true));
}

#[test]
fn opening_a_protected_xlsx_leaves_no_decrypted_copy_on_disk() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "Protegida.xlsx", PROTECTED_XLSX).id;
    let original = workspace.root().join("Protegida.xlsx");

    workspace.open_table_as(id, None, Some("folio123")).unwrap();
    workspace.open_table_sheet(id, 2).unwrap();
    workspace.close_table(id);

    let leaked = files_holding(env.home(), b"xl/workbook.xml", &original);
    assert_eq!(leaked, Vec::<String>::new());
}

/// Files under `dir` (other than `skip`) whose bytes contain `needle`.
fn files_holding(dir: &Path, needle: &[u8], skip: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let bytes = fs::read(&path).unwrap_or_default();
            let hit = bytes.windows(needle.len()).any(|w| w == needle);
            if hit && path != skip {
                found.push(path.display().to_string());
            }
        }
    }
    found
}

#[test]
fn drm_epub_and_protected_xlsx_have_no_extracted_metadata() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let drm = epub_with("META-INF/rights.xml", b"<rights/>");
    let epub_id = indexed(&workspace, "Loja.epub", &drm).id;
    let xlsx_id = indexed(&workspace, "Protegida.xlsx", PROTECTED_XLSX).id;

    assert_eq!(workspace.document_metadata(epub_id).unwrap(), None);
    assert_eq!(workspace.document_metadata(xlsx_id).unwrap(), None);
}

#[test]
fn workbook_book_and_rtf_metadata_reach_the_cache_through_the_workspace() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let ids = index_all(&workspace);

    for id in ids {
        let first = workspace.document_metadata(id).unwrap().unwrap();
        let again = workspace.document_metadata(id).unwrap().unwrap();
        assert_eq!(first, again);
    }
    let sheets = workspace
        .document_metadata(index_all(&workspace)[0])
        .unwrap()
        .unwrap();
    assert_eq!(sheets.extra["sheets"], 1);
}

#[test]
fn odt_with_broken_content_is_valid_in_the_index() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let mimetype = b"application/vnd.oasis.opendocument.text".as_slice();
    let broken = zip_of(&[
        ("mimetype", mimetype),
        ("content.xml", b"<office:text".as_slice()),
    ]);

    let document = indexed(&workspace, "Quebrado.odt", &broken);

    assert_eq!((document.format, document.valid), (Format::Odt, true));
}

#[test]
fn fodt_ott_and_odm_are_not_recognized() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let mimetype = b"application/vnd.oasis.opendocument.text".as_slice();
    let odt = zip_of(&[("mimetype", mimetype)]);

    for name in ["Plano.fodt", "Modelo.ott", "Mestre.odm"] {
        let path = write_doc(&workspace, name, &odt);

        assert_eq!(workspace.index_file(&path).unwrap(), None, "{name}");
    }
}

#[test]
fn odt_shows_in_tree_search_favorites_and_recents() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let bytes = crate::readers::test_odt::odt("<text:p>oi</text:p>");
    let id = indexed(&workspace, "Carta.odt", &bytes).id;
    workspace.add_favorite_document(id).unwrap();
    workspace.record_opened(id).unwrap();

    let tree = workspace.documents_inside(None).unwrap();
    let favorites = workspace.favorites().unwrap();
    let recents = workspace.recent_documents(10).unwrap();

    let in_tree = tree.iter().find(|d| d.name == "Carta.odt").unwrap();
    assert_eq!((in_tree.format, in_tree.valid), (Format::Odt, true));
    assert_found_by_format(&workspace, "Carta.odt", Format::Odt);
    let favorite = favorites.iter().find(|f| f.name == "Carta.odt").unwrap();
    assert_eq!(favorite.format, Some(Format::Odt));
    let recent = recents.iter().find(|r| r.name == "Carta.odt").unwrap();
    assert_eq!((recent.format, recent.valid), (Format::Odt, true));
}
