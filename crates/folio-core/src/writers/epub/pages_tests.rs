use std::io::Cursor;

use crate::documents::test_docs::write_doc;
use crate::model::Block;
use crate::workspace::test_env::TestEnv;

use super::tests::{book, chapter, paragraph, part};
use super::*;

/// The bytes of `book` written with `contents` and `pages`.
fn paged(book: Book, contents: Contents, pages: Vec<PageStart>) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    write_paged_epub(book, contents, pages, &mut out).unwrap();
    out.into_inner()
}

fn page(label: &str, chapter: usize, before: usize) -> PageStart {
    PageStart {
        label: label.to_string(),
        chapter,
        before,
    }
}

/// A book with the chapters "Um" and "Dois".
fn two_chapters() -> Book {
    book(vec![
        chapter("Um", vec![paragraph("a"), paragraph("b")]),
        chapter("Dois", vec![paragraph("c")]),
    ])
}

/// The page break of the page `label`, with the id `id`.
fn page_break(id: &str, label: &str) -> String {
    format!(
        r#"<div epub:type="pagebreak" role="doc-pagebreak" id="{id}" aria-label="{label}"></div>"#
    )
}

#[test]
fn paged_epub_marks_where_each_page_starts() {
    let pages = vec![page("iv", 0, 0), page("1", 0, 1), page("2", 1, 0)];

    let bytes = paged(two_chapters(), Contents::default(), pages);

    let first = part(&bytes, "EPUB/chapter-001.xhtml");
    let (cover, one) = (page_break("page-iv", "iv"), page_break("page-1", "1"));
    let body = format!("<body>{cover}<p>a</p>{one}<p>b</p></body>");
    assert!(first.contains(&body), "{first}");
    assert!(first.contains(r#"xmlns:epub="http://www.idpf.org/2007/ops""#));
    let second = part(&bytes, "EPUB/chapter-002.xhtml");
    let two = page_break("page-2", "2");
    assert!(second.contains(&format!("<body>{two}<p>c</p>")), "{second}");
}

#[test]
fn paged_epub_lists_its_pages() {
    let pages = vec![page("iv", 0, 0), page("<1>", 1, 0)];

    let bytes = paged(two_chapters(), Contents::default(), pages);

    let nav = part(&bytes, "EPUB/nav.xhtml");
    let list = concat!(
        r#"</nav><nav epub:type="page-list" hidden="hidden"><ol>"#,
        r#"<li><a href="chapter-001.xhtml#page-iv">iv</a></li>"#,
        r#"<li><a href="chapter-002.xhtml#page-_1_">&lt;1&gt;</a></li>"#,
        "</ol></nav></body>",
    );
    assert!(nav.contains(list), "{nav}");
}

/// A mark called `id` before block `before` of the first chapter.
fn mark(before: usize, id: &str) -> Contents {
    let mark = Mark {
        chapter: 0,
        before,
        id: id.to_string(),
    };
    Contents {
        marks: vec![mark],
        ..Contents::default()
    }
}

#[test]
fn page_mark_leaves_the_id_of_a_heading_alone() {
    let title = Block::Heading {
        level: 1,
        content: vec![crate::model::Inline::Text("Um".to_string())],
    };
    let book = book(vec![chapter("Um", vec![title])]);

    let bytes = paged(book, mark(0, "titulo"), vec![page("1", 0, 0)]);

    let document = part(&bytes, "EPUB/chapter-001.xhtml");
    let body = format!(r#"{}<h1 id="titulo">Um</h1>"#, page_break("page-1", "1"));
    assert!(document.contains(&body), "{document}");
}

#[test]
fn page_ids_do_not_clash_with_marks() {
    let pages = vec![page("1", 0, 0), page("1", 0, 1)];

    let bytes = paged(two_chapters(), mark(2, "page-1"), pages);

    let document = part(&bytes, "EPUB/chapter-001.xhtml");
    let ids: Vec<&str> = document
        .split(r#" id=""#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert_eq!(ids, ["page-1-2", "page-1-3", "page-1"]);
}

#[test]
fn epub_without_pages_has_no_page_list() {
    let bytes = paged(two_chapters(), Contents::default(), Vec::new());

    let nav = part(&bytes, "EPUB/nav.xhtml");
    assert!(!nav.contains("page-list"), "{nav}");
    let document = part(&bytes, "EPUB/chapter-001.xhtml");
    assert!(!document.contains("xmlns:epub"), "{document}");
}

#[test]
fn page_of_a_missing_block_is_ignored() {
    let pages = vec![page("1", 0, 0), page("2", 0, 2), page("3", 7, 0)];

    let bytes = paged(two_chapters(), Contents::default(), pages);

    let nav = part(&bytes, "EPUB/nav.xhtml");
    assert!(nav.contains("#page-1\">1</a>"), "{nav}");
    assert_eq!(nav.matches("#page-").count(), 1, "{nav}");
}

#[test]
fn folio_reads_the_toc_of_a_paged_epub() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let pages = vec![page("1", 0, 0)];
    let bytes = paged(two_chapters(), Contents::default(), pages);
    let path = write_doc(&workspace, "Livro.epub", &bytes);
    let id = workspace.index_file(&path).unwrap().unwrap().id;

    let toc = workspace.open_epub(id).unwrap().toc;

    let labels: Vec<&str> = toc.iter().map(|entry| entry.label.as_str()).collect();
    assert_eq!(labels, ["Um", "Dois"]);
}
