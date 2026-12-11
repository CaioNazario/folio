//! Tests of the EPUB commands.

use uuid::Uuid;

use super::super::layout::Layout;
use super::super::test_books::{Book, epub, xhtml};
use super::super::types::EpubChapterInfo;
use crate::documents::test_docs::write_doc;
use crate::recents::ReadingPosition;
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

fn book(workspace: &Workspace, name: &str, bytes: &[u8]) -> Uuid {
    let path = write_doc(workspace, name, bytes);
    workspace.index_file(&path).unwrap().unwrap().id
}

/// A document `name` holding `bytes`, in the recents.
fn opened(workspace: &Workspace, name: &str, bytes: &[u8]) -> Uuid {
    let id = book(workspace, name, bytes);
    workspace.record_opened(id).unwrap();
    id
}

fn two_chapters() -> Vec<u8> {
    let chapters = vec![
        xhtml("um.xhtml", "Um", "<p>a</p>"),
        xhtml("dois.xhtml", "Dois", "<p>b</p>"),
    ];
    epub(&Book {
        chapters,
        ..Book::default()
    })
}

const REFLOWABLE: EpubChapterInfo = EpubChapterInfo {
    layout: Layout::Reflowable,
    width: None,
    height: None,
};

#[test]
fn open_epub_returns_chapters_toc_and_saved_position() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = book(&workspace, "Livro.epub", &two_chapters());

    let opened = workspace.open_epub(id).unwrap();

    assert_eq!(opened.chapters, [REFLOWABLE, REFLOWABLE]);
    let labels: Vec<&str> = opened.toc.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(labels, ["Um", "Dois"]);
    assert_eq!(opened.position, None);
}

#[test]
fn epub_over_max_document_bytes_is_too_large() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let bytes = two_chapters();
    let id = book(&workspace, "Livro.epub", &bytes);
    let limit = bytes.len() as u64 - 1;
    workspace.epubs.use_max_bytes(limit);

    let result = workspace.open_epub(id);

    assert!(matches!(result, Err(crate::Error::TooLarge { limit: l }) if l == limit));
}

#[test]
fn epub_inflating_past_limit_is_read_failed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let zeros = vec![0u8; 4 * 1024 * 1024];
    let bytes = crate::sheets::test_books::with_part(&two_chapters(), "OEBPS/zeros.bin", &zeros);
    let id = book(&workspace, "Bomba.epub", &bytes);
    workspace.epubs.use_max_bytes(1024 * 1024);

    let result = workspace.open_epub(id);

    assert!((bytes.len() as u64) < 1024 * 1024);
    assert!(matches!(result, Err(crate::Error::ReadFailed(_))));
}

#[test]
fn drm_epub_does_not_open() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let chapters = vec![xhtml("um.xhtml", "Um", "<p>a</p>")];
    let files = vec![("META-INF/rights.xml", b"<rights/>".to_vec())];
    let id = book(
        &workspace,
        "Loja.epub",
        &epub(&Book {
            chapters,
            files,
            ..Book::default()
        }),
    );

    let result = workspace.open_epub(id);

    assert!(matches!(result, Err(crate::Error::DrmProtected(found)) if found == id));
}

#[test]
fn close_epub_releases_the_book() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = book(&workspace, "Livro.epub", &two_chapters());
    workspace.open_epub(id).unwrap();

    workspace.close_epub(id);

    assert!(workspace.epubs.get(id).is_none());
}

#[test]
fn chapter_position_is_accepted_only_for_epub() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let [epub_id, txt_id] = [
        ("Livro.epub", two_chapters()),
        ("Notas.txt", b"texto".to_vec()),
    ]
    .map(|(name, bytes)| opened(&workspace, name, &bytes));
    let at = |chapter, fraction| ReadingPosition::Chapter { chapter, fraction };

    workspace.save_position(epub_id, at(2, 0.25)).unwrap();

    let reopened = workspace.open_epub(epub_id).unwrap().position;
    assert_eq!(reopened, Some(at(2, 0.25)));
    let refused = [
        (txt_id, at(1, 0.5)),
        (epub_id, at(0, 0.5)),
        (epub_id, at(1, 1.5)),
    ];
    for (id, position) in refused {
        let saved = workspace.save_position(id, position);
        assert!(matches!(saved, Err(crate::Error::InvalidPosition)));
    }
}

#[test]
fn saved_chapter_past_the_end_falls_on_the_last() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = book(&workspace, "Livro.epub", &two_chapters());
    workspace.record_opened(id).unwrap();
    let saved = ReadingPosition::Chapter {
        chapter: 9,
        fraction: 0.5,
    };
    workspace.save_position(id, saved).unwrap();

    let opened = workspace.open_epub(id).unwrap();

    let last = ReadingPosition::Chapter {
        chapter: 2,
        fraction: 0.5,
    };
    assert_eq!(opened.position, Some(last));
}
