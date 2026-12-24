//! Tests of the table of contents and of the marks.

use std::io::Cursor;

use super::tests::{book, chapter, paragraph, part};
use super::*;
use crate::documents::test_docs::write_doc;
use crate::epub::TocEntry;
use crate::model::{Block, Inline};
use crate::workspace::test_env::TestEnv;

/// The bytes of `book` written with `contents`.
fn written_with(book: Book, contents: Contents) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    write_epub_with(book, contents, &mut out).unwrap();
    out.into_inner()
}

/// What the core's reader opens the EPUB `bytes` as: its table of contents
/// and the HTML of each chapter.
fn reopened(bytes: &[u8]) -> (Vec<TocEntry>, Vec<String>) {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let path = write_doc(&workspace, "Livro.epub", bytes);
    let id = workspace.index_file(&path).unwrap().unwrap().id;
    let open = workspace.open_epub(id).unwrap();
    let chapters = (1..)
        .take(open.chapters.len())
        .map(|number| workspace.epub_chapter(id, number).unwrap().html);
    (open.toc, chapters.collect())
}

/// A book with the chapters "Um" and "Dois".
fn two_chapters() -> Book {
    book(vec![
        chapter("Um", vec![paragraph("Primeiro.")]),
        chapter("Dois", vec![paragraph("Segundo.")]),
    ])
}

fn item(label: &str, level: u8, chapter: usize) -> TocItem {
    TocItem {
        label: label.to_string(),
        level,
        chapter,
        mark: None,
    }
}

/// An entry the reader lists, leading to `chapter` (from 1).
fn entry(label: &str, chapter: u32, children: Vec<TocEntry>) -> TocEntry {
    TocEntry {
        label: label.to_string(),
        chapter: Some(chapter),
        anchor: None,
        children,
    }
}

/// The table of contents the reader finds in two chapters listed as `toc`.
fn toc_of(toc: Vec<TocItem>) -> Vec<TocEntry> {
    let contents = Contents {
        toc,
        ..Contents::default()
    };
    reopened(&written_with(two_chapters(), contents)).0
}

#[test]
fn write_epub_nests_the_table_of_contents() {
    let toc = toc_of(vec![
        item("Parte", 1, 0),
        item("Seção", 2, 0),
        item("Fim", 1, 1),
    ]);

    let section = entry("Seção", 1, vec![]);
    assert_eq!(
        toc,
        [entry("Parte", 1, vec![section]), entry("Fim", 2, vec![])]
    );
}

fn mark(chapter: usize, before: usize, id: &str) -> Mark {
    Mark {
        chapter,
        before,
        id: id.to_string(),
    }
}

/// An item of the first chapter that leads to the mark `id`.
fn item_at(id: &str) -> TocItem {
    TocItem {
        mark: Some(id.to_string()),
        ..item("Ponto", 1, 0)
    }
}

#[test]
fn toc_entry_leads_to_its_mark() {
    let book = book(vec![chapter("Um", vec![paragraph("a"), paragraph("b")])]);
    let contents = Contents {
        toc: vec![item_at("2 a:b")],
        marks: vec![mark(0, 1, "2 a:b")],
    };

    let (toc, chapters) = reopened(&written_with(book, contents));

    let anchor = toc.first().and_then(|entry| entry.anchor.as_deref());
    assert_eq!(anchor, Some("_2_a_b"), "{toc:?}");
    assert!(chapters[0].contains(r#"id="_2_a_b""#), "{chapters:?}");
}

/// What goes inside the `<body>` of the only chapter, with `blocks` and a
/// mark before each block of `marks`.
fn marked(blocks: Vec<Block>, marks: &[(usize, &str)]) -> String {
    let contents = Contents {
        marks: marks.iter().map(|(at, id)| mark(0, *at, id)).collect(),
        ..Contents::default()
    };
    let bytes = written_with(book(vec![chapter("Um", blocks)]), contents);
    let document = part(&bytes, "EPUB/chapter-001.xhtml");
    let body = document.split_once("<body>").map_or("", |(_, rest)| rest);
    body.trim_end_matches("</body></html>").to_string()
}

fn text(text: &str) -> Vec<Inline> {
    vec![Inline::Text(text.to_string())]
}

#[test]
fn mark_of_a_heading_is_its_own_id() {
    let heading = Block::Heading {
        level: 2,
        content: text("Título"),
    };

    let body = marked(vec![heading, paragraph("Texto.")], &[(0, "a"), (1, "b")]);

    assert_eq!(body, r#"<h2 id="a">Título</h2><p id="b">Texto.</p>"#);
}

/// A list, a code block, an image and a table.
fn blocks_without_id() -> Vec<Block> {
    let list = Block::List {
        ordered: false,
        items: vec![vec![paragraph("item")]],
    };
    let code = Block::Code {
        language: None,
        text: "x".to_string(),
    };
    let image = Block::Image {
        bytes: b"png".to_vec(),
        mime: "image/png".to_string(),
        alt: String::new(),
    };
    let table = Block::Table {
        rows: vec![vec![text("c")]],
    };
    vec![list, code, image, table]
}

#[test]
fn mark_before_a_block_without_id_keeps_the_xhtml_valid() {
    let marks = [(0, "l"), (1, "c"), (2, "i"), (3, "t")];
    let body = marked(blocks_without_id(), &marks);

    let expected = concat!(
        r#"<div id="l"></div><ul><li><p>item</p></li></ul>"#,
        r#"<div id="c"></div><pre><code>x</code></pre>"#,
        r#"<div id="i"></div><figure><img src="images/image-001.png" alt=""/></figure>"#,
        r#"<div id="t"></div><table><tr><td>c</td></tr></table>"#,
    );
    assert_eq!(body, expected);
}

#[test]
fn two_marks_can_share_a_block() {
    let marks = [(0, "a b"), (0, "a_b")];

    let body = marked(vec![paragraph("Texto.")], &marks);

    assert_eq!(body, r#"<div id="a_b-2"></div><p id="a_b">Texto.</p>"#);
}

#[test]
fn mark_at_the_end_of_a_chapter_is_kept() {
    let body = marked(vec![paragraph("Texto.")], &[(1, "fim")]);

    assert_eq!(body, r#"<p>Texto.</p><div id="fim"></div>"#);
}

#[test]
fn toc_level_that_skips_nests_once() {
    let toc = toc_of(vec![
        item("A", 1, 0),
        item("B", 3, 0),
        item("C", 2, 0),
        item("D", 1, 1),
    ]);

    let under_a = vec![entry("B", 1, vec![]), entry("C", 1, vec![])];
    assert_eq!(toc, [entry("A", 1, under_a), entry("D", 2, vec![])]);
}

#[test]
fn toc_can_start_below_the_first_level() {
    let toc = toc_of(vec![
        item("A", 3, 0),
        item("B", 4, 0),
        item("C", 2, 1),
        item("D", 1, 1),
    ]);

    let under_a = vec![entry("B", 1, vec![])];
    assert_eq!(
        toc,
        [
            entry("A", 1, under_a),
            entry("C", 2, vec![]),
            entry("D", 2, vec![])
        ]
    );
}

#[test]
fn blank_toc_label_takes_the_chapter_title() {
    let toc = toc_of(vec![item("  ", 1, 1)]);

    assert_eq!(toc, [entry("Dois", 2, vec![])]);
}

#[test]
fn toc_entry_with_a_missing_mark_leads_to_its_chapter() {
    let contents = Contents {
        toc: vec![item_at("nenhuma"), item_at("depois do fim")],
        marks: vec![mark(0, 9, "depois do fim")],
    };

    let (toc, _) = reopened(&written_with(two_chapters(), contents));

    let chapter = entry("Ponto", 1, vec![]);
    assert_eq!(toc, [chapter.clone(), chapter]);
}

#[test]
fn toc_entry_of_a_missing_chapter_is_left_out_and_its_children_go_up() {
    let toc = toc_of(vec![
        item("A", 1, 0),
        item("Sumiu", 1, 7),
        item("B", 2, 0),
        item("C", 1, 1),
        item("Sumiu também", 2, 7),
        item("D", 3, 1),
        item("E", 2, 1),
    ]);

    let under_c = vec![entry("D", 2, vec![]), entry("E", 2, vec![])];
    assert_eq!(
        toc,
        [
            entry("A", 1, vec![]),
            entry("B", 1, vec![]),
            entry("C", 2, under_c),
        ]
    );
}

/// The deepest nesting of `<ol>` in `nav`, and the depth left open.
fn list_depth(nav: &str) -> (usize, usize) {
    let mut depth: usize = 0;
    let mut deepest = 0;
    for tag in nav.split('<') {
        depth += usize::from(tag.starts_with("ol>"));
        depth -= usize::from(tag.starts_with("/ol>"));
        deepest = deepest.max(depth);
    }
    (deepest, depth)
}

#[test]
fn deep_toc_is_written() {
    let contents = Contents {
        toc: (1..=u8::MAX).map(|level| item("n", level, 0)).collect(),
        ..Contents::default()
    };

    let nav = part(&written_with(two_chapters(), contents), "EPUB/nav.xhtml");

    assert_eq!(nav.matches("<a href=").count(), 255);
    assert_eq!(list_depth(&nav), (32, 0));
}

#[test]
fn code_is_shown_without_ligatures() {
    let css = part(
        &written_with(two_chapters(), Contents::default()),
        "EPUB/style.css",
    );

    let rule = "pre, code { font-family: monospace; font-variant-ligatures: none; }";
    assert!(css.contains(rule), "{css}");
}

#[test]
fn toc_that_leads_nowhere_lists_the_chapters() {
    let contents = Contents {
        toc: vec![item("Sumiu", 1, 7), item("Sumiu também", 2, 8)],
        ..Contents::default()
    };

    let nav = part(&written_with(two_chapters(), contents), "EPUB/nav.xhtml");

    let chapters = concat!(
        r#"<ol><li><a href="chapter-001.xhtml">Um</a></li>"#,
        r#"<li><a href="chapter-002.xhtml">Dois</a></li></ol>"#,
    );
    assert!(nav.contains(chapters), "{nav}");
}
