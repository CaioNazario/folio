//! Tests of the library listing.

use std::fs::File;
use std::time::{Duration, SystemTime};

use uuid::Uuid;

use super::*;
use crate::documents::index::mark_missing;
use crate::documents::test_docs::write_doc;
use crate::readers::test_docx::{app, core, docx_with};
use crate::recents::ReadingPosition;
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

fn listed(workspace: &Workspace) -> Vec<LibraryDocument> {
    let query = LibraryQuery::default();
    workspace.query_library(&query).unwrap().documents
}

fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, path, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

/// Indexes a document last modified `seconds` after the epoch.
fn changed_at(workspace: &Workspace, path: &str, seconds: u64) {
    let path = write_doc(workspace, path, b"a");
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
    let file = File::options()
        .write(true)
        .open(path.resolve(workspace.root()));
    file.unwrap().set_modified(mtime).unwrap();
    workspace.index_file(&path).unwrap().unwrap();
}

/// Indexes a document and caches its metadata, as the extraction does.
fn extracted(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
    let id = indexed(workspace, path, content);
    workspace.document_metadata(id).unwrap().unwrap();
    id
}

/// A DOCX whose `core.xml` holds `properties`.
fn docx_of(properties: &str) -> Vec<u8> {
    let core = core(properties);
    docx_with("", &[("docProps/core.xml", core.as_bytes())])
}

fn docx_of_pages(pages: u32) -> Vec<u8> {
    let app = app(&format!("<Pages>{pages}</Pages>"));
    docx_with("", &[("docProps/app.xml", app.as_bytes())])
}

fn with_repeated_subjects(workspace: &Workspace) {
    let properties = "<dc:subject>Redes</dc:subject>\
        <cp:keywords>redes; Sockets, sockets, Ética, ÉTICA</cp:keywords>";
    extracted(workspace, "tese.docx", &docx_of(properties));
    let tags = b"---\ntags:\n  - \"  TCP \"\n  - \"   \"\n  - tcp\n---\n";
    extracted(workspace, "tags.md", tags);
}

fn cached_and_uncached(workspace: &Workspace) {
    let properties = "<dc:title>Tese</dc:title><dc:creator>Ana</dc:creator>\
        <dc:subject>Redes</dc:subject><dc:language>pt-BR</dc:language>\
        <dcterms:created>1970-01-01T00:00:05Z</dcterms:created>";
    indexed(workspace, "sem cache.docx", &docx_of(properties));
    extracted(workspace, "com cache.docx", &docx_of(properties));
    extracted(workspace, "secao.md", b"Corpo\n\n## Parte um\n");
}

/// The protected one keeps a row cached before it was locked.
fn open_locked_and_broken(workspace: &Workspace) {
    let tese = docx_of("<dc:title>Tese</dc:title><dc:creator>Ana</dc:creator>");
    extracted(workspace, "aberto.docx", &tese);
    let locked = extracted(workspace, "trancado.docx", &tese);
    let sql = "UPDATE documents SET protected = 1 WHERE id = ?1";
    workspace.conn().execute(sql, [locked.to_string()]).unwrap();
    indexed(workspace, "quebrado.docx", b"not a zip");
}

/// Name, validity, protection, title and author.
type Status = (String, bool, bool, String, Option<String>);

fn status_row(
    name: &str,
    valid: bool,
    protected: bool,
    title: &str,
    author: Option<&str>,
) -> Status {
    let author = author.map(str::to_string);
    (name.into(), valid, protected, title.into(), author)
}

/// Opens four documents, in order, and reads three of them part of the way.
fn open_and_read(env: &TestEnv, workspace: &Workspace) {
    let scrolled = indexed(workspace, "lido.txt", b"a");
    let paged = extracted(workspace, "paginas.docx", &docx_of_pages(8));
    let sheet = indexed(workspace, "tabela.csv", b"a\n1\n");
    let opened = indexed(workspace, "aberto.txt", b"a");
    indexed(workspace, "nunca.txt", b"a");
    open_in_order(env, workspace, &[scrolled, paged, sheet, opened]);
    let half = ReadingPosition::Scroll { fraction: 0.5 };
    read_up_to(workspace, scrolled, half);
    read_up_to(workspace, paged, ReadingPosition::Page { page: 2 });
    read_up_to(workspace, sheet, ReadingPosition::Row { row: 1 });
}

/// The nth of `ids`, from 1, is opened at n seconds.
fn open_in_order(env: &TestEnv, workspace: &Workspace, ids: &[Uuid]) {
    for (id, second) in ids.iter().zip(1..) {
        env.clock.set(second * 1_000);
        workspace.record_opened(*id).unwrap();
    }
}

/// Two documents read up to page 2 of 8; one turns invalid after that, its
/// cached row still matching the file.
fn broken_and_control(env: &TestEnv, workspace: &Workspace) {
    let thesis = docx_of_thesis();
    let kept = extracted(workspace, "aberto.docx", &thesis);
    let broken = extracted(workspace, "quebrado.docx", &thesis);
    open_in_order(env, workspace, &[kept, broken]);
    for id in [kept, broken] {
        read_up_to(workspace, id, ReadingPosition::Page { page: 2 });
    }
    let sql = "UPDATE documents SET valid = 0 WHERE id = ?1";
    workspace.conn().execute(sql, [broken.to_string()]).unwrap();
}

fn docx_of_thesis() -> Vec<u8> {
    let core = core("<dc:title>Tese</dc:title><dc:creator>Ana</dc:creator>");
    let app = app("<Pages>8</Pages>");
    let parts = [
        ("docProps/core.xml", core.as_bytes()),
        ("docProps/app.xml", app.as_bytes()),
    ];
    docx_with("", &parts)
}

/// Three cached documents; after that the index sees one change only its
/// size and another only its date.
fn fresh_and_stale(workspace: &Workspace) {
    let thesis = docx_of_thesis();
    extracted(workspace, "em dia.docx", &thesis);
    let size = extracted(workspace, "tamanho.docx", &thesis);
    let date = extracted(workspace, "data.docx", &thesis);
    update(workspace, "UPDATE documents SET size = size + 1", size);
    let sql = "UPDATE documents SET modified_at = modified_at + 1";
    update(workspace, sql, date);
}

/// Two cached documents; one row is then marked as of the first extraction.
fn current_and_older(workspace: &Workspace) {
    let thesis = docx_of_thesis();
    extracted(workspace, "atual.docx", &thesis);
    let older = extracted(workspace, "antigo.docx", &thesis);
    let sql = r#"UPDATE document_metadata SET extra = '{"folio:extraction":1}'
         WHERE document_id = ?1"#;
    workspace.conn().execute(sql, [older.to_string()]).unwrap();
}

/// Runs `sql` on the row of the document `id` alone.
fn update(workspace: &Workspace, sql: &str, id: Uuid) {
    let sql = format!("{sql} WHERE id = ?1");
    workspace.conn().execute(&sql, [id.to_string()]).unwrap();
}

fn read_up_to(workspace: &Workspace, id: Uuid, position: ReadingPosition) {
    workspace.save_position(id, position).unwrap();
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

/// Author, subjects, language and date.
type Declared = (Option<String>, Vec<String>, Option<String>, Option<i64>);

/// What the metadata gives a document: title, what it declares and section.
fn described(d: LibraryDocument) -> (String, Declared, Option<String>) {
    let declared = (d.author, d.subjects, d.language, d.document_date);
    (d.title, declared, d.section)
}

fn names(documents: &[LibraryDocument]) -> Vec<&str> {
    documents.iter().map(|doc| doc.name.as_str()).collect()
}

#[test]
fn empty_workspace_gives_an_empty_library() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    assert_eq!(listed(&workspace), []);
}

#[test]
fn missing_documents_are_left_out() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, "Fica.txt", b"a");
    let gone = indexed(&workspace, "Sumiu.txt", b"a");
    mark_missing(&mut workspace.conn(), gone, 1).unwrap();

    assert_eq!(names(&listed(&workspace)), ["Fica.txt"]);
}

#[test]
fn documents_come_from_the_newest_change_to_the_oldest() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    changed_at(&workspace, "Velho.txt", 1_000);
    changed_at(&workspace, "Empate B.txt", 2_000);
    changed_at(&workspace, "Novo.txt", 3_000);
    changed_at(&workspace, "Empate A.txt", 2_000);

    assert_eq!(
        names(&listed(&workspace)),
        ["Novo.txt", "Empate A.txt", "Empate B.txt", "Velho.txt"]
    );
}

#[test]
fn title_comes_from_the_metadata_trimmed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    extracted(&workspace, "nota.md", b"---\ntitle: \"  Redes  \"\n---\n");

    assert_eq!(listed(&workspace)[0].title, "Redes");
}

#[test]
fn title_falls_back_to_the_name_without_extension() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    extracted(&workspace, "Notas.v2.md", b"Corpo\n");
    extracted(&workspace, "branco.md", b"---\ntitle: \"   \"\n---\n");
    extracted(&workspace, "com.md", b"---\ntitle: Titulado\n---\n");

    let mut titles: Vec<_> = listed(&workspace).into_iter().map(|d| d.title).collect();
    titles.sort();

    assert_eq!(titles, ["Notas.v2", "Titulado", "branco"]);
}

#[test]
fn subjects_join_subject_and_keywords_without_repeats() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    with_repeated_subjects(&workspace);

    let mut subjects: Vec<_> = listed(&workspace)
        .into_iter()
        .map(|d| (d.name, d.subjects))
        .collect();
    subjects.sort();

    assert_eq!(
        subjects,
        [
            ("tags.md".to_string(), strings(&["TCP"])),
            (
                "tese.docx".to_string(),
                strings(&["Redes", "Sockets", "Ética"])
            ),
        ]
    );
}

#[test]
fn document_without_cached_metadata_appears_with_its_name() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    cached_and_uncached(&workspace);

    let mut read: Vec<_> = listed(&workspace).into_iter().map(described).collect();
    read.sort();

    let text = |value: &str| Some(value.to_string());
    let tese = (text("Ana"), strings(&["Redes"]), text("pt-BR"), Some(5_000));
    let nothing = (None, Vec::new(), None, None);
    assert_eq!(
        read,
        [
            ("Tese".to_string(), tese, None),
            ("secao".to_string(), nothing.clone(), text("Parte um")),
            ("sem cache".to_string(), nothing, None),
        ]
    );
}

#[test]
fn protected_and_invalid_documents_appear_with_their_names() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    open_locked_and_broken(&workspace);

    let mut read: Vec<_> = listed(&workspace)
        .into_iter()
        .map(|d| (d.name, d.valid, d.protected, d.title, d.author))
        .collect();
    read.sort();

    let row = status_row;
    assert_eq!(
        read,
        [
            row("aberto.docx", true, false, "Tese", Some("Ana")),
            row("quebrado.docx", false, false, "quebrado", None),
            row("trancado.docx", true, true, "trancado", None),
        ]
    );
}

#[test]
fn project_is_the_first_folder_and_empty_at_the_root() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, "Faculdade/Redes/fundo.txt", b"a");
    indexed(&workspace, "raiz.txt", b"a");

    let mut read: Vec<_> = listed(&workspace)
        .into_iter()
        .map(|d| (d.name, d.project))
        .collect();
    read.sort();

    assert_eq!(
        read,
        [
            ("fundo.txt".to_string(), Some("Faculdade".to_string())),
            ("raiz.txt".to_string(), None),
        ]
    );
}

#[test]
fn opened_at_and_progress_come_from_the_recents() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    open_and_read(&env, &workspace);

    let mut read: Vec<_> = listed(&workspace)
        .into_iter()
        .map(|d| (d.name, d.opened_at, d.progress))
        .collect();
    read.sort_by(|a, b| a.0.cmp(&b.0));

    let row = |name: &str, opened_at, progress| (name.to_string(), opened_at, progress);
    assert_eq!(
        read,
        [
            row("aberto.txt", Some(4_000), None),
            row("lido.txt", Some(1_000), Some(0.5)),
            row("nunca.txt", None, None),
            row("paginas.docx", Some(2_000), Some(0.25)),
            row("tabela.csv", Some(3_000), None),
        ]
    );
}

#[test]
fn listing_does_not_open_any_file() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let tese = docx_of("<dc:title>Tese</dc:title>");
    extracted(&workspace, "Faculdade/tese.docx", &tese);
    indexed(&workspace, "nota.txt", b"a");
    let before = listed(&workspace);

    std::fs::remove_dir_all(workspace.root().join("Faculdade")).unwrap();
    std::fs::remove_file(workspace.root().join("nota.txt")).unwrap();
    let after = listed(&workspace);

    let mut titles: Vec<_> = after.iter().map(|d| d.title.as_str()).collect();
    titles.sort();
    assert_eq!(titles, ["Tese", "nota"]);
    assert_eq!(after, before);
}

#[test]
fn an_invalid_document_ignores_an_old_cache() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    broken_and_control(&env, &workspace);

    let mut read: Vec<_> = listed(&workspace)
        .into_iter()
        .map(|d| (d.name, d.title, d.author, d.progress))
        .collect();
    read.sort_by(|a, b| a.0.cmp(&b.0));

    let row = |name: &str, title: &str, author: Option<&str>, progress| {
        let author = author.map(str::to_string);
        (name.to_string(), title.to_string(), author, progress)
    };
    assert_eq!(
        read,
        [
            row("aberto.docx", "Tese", Some("Ana"), Some(0.25)),
            row("quebrado.docx", "quebrado", None, None),
        ]
    );
}

#[test]
fn author_and_language_are_trimmed_and_blank_ones_are_left_out() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let padded = b"---\nauthor: \"  Ana \"\nlanguage: \" pt-BR  \"\n---\n";
    extracted(&workspace, "aparado.md", padded);
    let blank = b"---\nauthor: \"   \"\nlanguage: \"  \"\n---\n";
    extracted(&workspace, "branco.md", blank);

    let mut read: Vec<_> = listed(&workspace)
        .into_iter()
        .map(|d| (d.name, d.author, d.language))
        .collect();
    read.sort();

    let text = |value: &str| Some(value.to_string());
    assert_eq!(
        read,
        [
            ("aparado.md".to_string(), text("Ana"), text("pt-BR")),
            ("branco.md".to_string(), None, None),
        ]
    );
}

#[test]
fn stale_metadata_is_left_out() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    fresh_and_stale(&workspace);

    let mut read: Vec<_> = listed(&workspace)
        .into_iter()
        .map(|d| (d.name, d.title))
        .collect();
    read.sort();

    let row = |name: &str, title: &str| (name.to_string(), title.to_string());
    assert_eq!(
        read,
        [
            row("data.docx", "data"),
            row("em dia.docx", "Tese"),
            row("tamanho.docx", "tamanho"),
        ]
    );
}

#[test]
fn metadata_from_an_older_extraction_is_left_out() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    current_and_older(&workspace);

    let mut read: Vec<_> = listed(&workspace)
        .into_iter()
        .map(|d| (d.name, d.title))
        .collect();
    read.sort();

    let row = |name: &str, title: &str| (name.to_string(), title.to_string());
    assert_eq!(
        read,
        [row("antigo.docx", "antigo"), row("atual.docx", "Tese")]
    );
}

#[test]
fn a_protected_document_takes_no_progress_from_an_old_cache() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = extracted(&workspace, "tese.docx", &docx_of_thesis());
    open_in_order(&env, &workspace, &[id]);
    read_up_to(&workspace, id, ReadingPosition::Page { page: 2 });

    let open = listed(&workspace)[0].progress;
    update(&workspace, "UPDATE documents SET protected = 1", id);
    let locked = listed(&workspace)[0].progress;

    assert_eq!((open, locked), (Some(0.25), None));
}
