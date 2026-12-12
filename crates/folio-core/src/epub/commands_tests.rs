//! Tests of the EPUB commands.

use uuid::Uuid;

use super::super::layout::Layout;
use super::super::test_books::{Book, epub, xhtml};
use super::super::types::{EpubChapter, EpubChapterInfo};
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

#[test]
fn epub_chapter_of_changed_book_returns_document_changed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = book(&workspace, "Livro.epub", &two_chapters());
    workspace.open_epub(id).unwrap();
    let other = epub(&Book {
        chapters: vec![xhtml("outro.xhtml", "Outro", "<p>mudou bastante</p>")],
        ..Book::default()
    });
    std::fs::write(workspace.root().join("Livro.epub"), other).unwrap();

    let result = workspace.epub_chapter(id, 1);

    assert!(matches!(result, Err(crate::Error::DocumentChanged(changed)) if changed == id));
}

#[test]
fn chapter_beyond_nesting_limit_is_read_failed_alone() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let deep = format!("{}a{}", "<div>".repeat(300), "</div>".repeat(300));
    let chapters = vec![
        xhtml("fundo.xhtml", "Fundo", &deep),
        xhtml("raso.xhtml", "Raso", "<p>b</p>"),
    ];
    let id = book(
        &workspace,
        "Livro.epub",
        &epub(&Book {
            chapters,
            ..Book::default()
        }),
    );

    let deep = workspace.epub_chapter(id, 1);
    let shallow = workspace.epub_chapter(id, 2).unwrap();

    assert!(matches!(deep, Err(crate::Error::ReadFailed(_))));
    assert_eq!(shallow.html, "<p>b</p>");
}

#[test]
fn broken_chapter_fails_and_the_others_open() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let mut broken = xhtml("quebrado.xhtml", "Quebrado", "<p>a");
    broken.content = broken.content.replace("</body>", "");
    let chapters = vec![broken, xhtml("inteiro.xhtml", "Inteiro", "<p>b</p>")];
    let id = book(
        &workspace,
        "Livro.epub",
        &epub(&Book {
            chapters,
            ..Book::default()
        }),
    );

    let broken = workspace.epub_chapter(id, 1);
    let whole = workspace.epub_chapter(id, 2).unwrap();

    assert!(matches!(broken, Err(crate::Error::ReadFailed(_))));
    assert_eq!(whole.html, "<p>b</p>");
}

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nIHDR";

/// `bytes` in base64, as a `data:` URL carries them.
fn base64_of(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The first chapter of the book `bytes`.
fn first_chapter(bytes: &[u8]) -> EpubChapter {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = book(&workspace, "Livro.epub", bytes);
    workspace.epub_chapter(id, 1).unwrap()
}

/// A book whose only chapter, `Text/cap.xhtml`, has `body`, with `files`
/// beside it.
fn chapter_book(body: &str, files: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    epub(&Book {
        chapters: vec![xhtml("Text/cap.xhtml", "Cap", body)],
        files,
        ..Book::default()
    })
}

#[test]
fn book_image_is_embedded_as_data_url() {
    use base64::Engine;
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let bytes = chapter_book(
        r#"<img src="../Images/capa.png" alt="Capa"/>"#,
        vec![("OEBPS/Images/capa.png", PNG.to_vec())],
    );
    let id = book(&workspace, "Livro.epub", &bytes);

    let chapter = workspace.epub_chapter(id, 1).unwrap();

    let data = base64::engine::general_purpose::STANDARD.encode(PNG);
    assert_eq!(
        chapter.html,
        format!(r#"<img src="data:image/png;base64,{data}" alt="Capa">"#)
    );
}

#[test]
fn missing_or_too_large_image_is_a_placeholder() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let mut large = PNG.to_vec();
    large.resize(10 * 1024 * 1024 + 1, 0);
    let bytes = chapter_book(
        r#"<img src="../Images/falta.png" alt="Falta"/><img src="../Images/grande.png" alt="Grande"/>"#,
        vec![("OEBPS/Images/grande.png", large)],
    );
    let id = book(&workspace, "Livro.epub", &bytes);

    let chapter = workspace.epub_chapter(id, 1).unwrap();

    assert_eq!(
        chapter.html,
        r#"<span data-folio-image="missing">Falta</span><span data-folio-image="too-large">Grande</span>"#
    );
}

#[test]
fn inline_svg_cover_becomes_an_image_with_embedded_href() {
    let cover = r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 600 800"><image width="600" height="800" xlink:href="../Images/capa.png"/></svg>"#;
    let bytes = chapter_book(cover, vec![("OEBPS/Images/capa.png", PNG.to_vec())]);

    let chapter = first_chapter(&bytes);

    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 600 800"><image width="600" height="800" xlink:href="data:image/png;base64,{}"/></svg>"#,
        base64_of(PNG)
    );
    let expected = format!(
        r#"<img src="data:image/svg+xml;base64,{}" alt="">"#,
        base64_of(svg.as_bytes())
    );
    assert_eq!(chapter.html, expected);
}

#[test]
fn link_to_another_chapter_becomes_folio_epub_scheme() {
    let link = r#"<a href="../Text/dois.xhtml#sec3">ir</a>"#;
    let chapters = vec![
        xhtml("Text/um.xhtml", "Um", link),
        xhtml("Text/dois.xhtml", "Dois", "<p>b</p>"),
    ];

    let chapter = first_chapter(&epub(&Book {
        chapters,
        ..Book::default()
    }));

    assert_eq!(
        chapter.html,
        r#"<a href="folio-epub:2#sec3" rel="noopener noreferrer">ir</a>"#
    );
}

/// A book whose only chapter, `Text/cap.xhtml`, has `head` and `body`, with
/// `files` beside it.
fn styled_book(head: &str, body: &str, files: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    let mut chapter = xhtml("Text/cap.xhtml", "Cap", body);
    chapter.content = chapter
        .content
        .replace("</head>", &format!("{head}</head>"));
    epub(&Book {
        chapters: vec![chapter],
        files,
        ..Book::default()
    })
}

#[test]
fn css_import_of_a_book_sheet_is_inlined_up_to_four_levels() {
    let sheets = [
        ("OEBPS/Styles/a.css", r#"@import "b.css";a{}"#),
        ("OEBPS/Styles/b.css", r#"@import "c.css";b{}"#),
        ("OEBPS/Styles/c.css", "@import 'd.css';c{}"),
        ("OEBPS/Styles/d.css", "@import url(e.css);d{}"),
        ("OEBPS/Styles/e.css", r#"@import "f.css";e{}"#),
        ("OEBPS/Styles/f.css", "f{}"),
    ];
    let files = sheets
        .iter()
        .map(|(p, c)| (*p, c.as_bytes().to_vec()))
        .collect();
    let head = r#"<link rel="stylesheet" type="text/css" href="../Styles/a.css"/>"#;

    let chapter = first_chapter(&styled_book(head, "<p>a</p>", files));

    assert_eq!(chapter.css, "e{}d{}c{}b{}a{}");
}

const OTF: &[u8] = b"OTTO\x00\x0a\x00\x80";

#[test]
fn css_url_of_book_image_and_font_becomes_data() {
    let css = r#"p{background:url(../Images/a.png)}@font-face{src:url("../Fonts/f.otf")}"#;
    let files = vec![
        ("OEBPS/Styles/a.css", css.as_bytes().to_vec()),
        ("OEBPS/Images/a.png", PNG.to_vec()),
        ("OEBPS/Fonts/f.otf", OTF.to_vec()),
    ];
    let head = r#"<link rel="stylesheet" href="../Styles/a.css"/>"#;

    let chapter = first_chapter(&styled_book(head, "<p>a</p>", files));

    let expected = format!(
        r#"p{{background:url("data:image/png;base64,{}")}}@font-face{{src:url("data:font/otf;base64,{}")}}"#,
        base64_of(PNG),
        base64_of(OTF)
    );
    assert_eq!(chapter.css, expected);
}

#[test]
fn css_url_outside_the_book_becomes_none() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let style = "<style>a{background:url(../../../x.png)}b{background:url(http://x/y.png)}</style>";
    let id = book(
        &workspace,
        "Livro.epub",
        &styled_book(style, "<p>a</p>", vec![]),
    );

    let chapter = workspace.epub_chapter(id, 1).unwrap();

    assert_eq!(chapter.css, "a{background:none}b{background:none}");
}

#[test]
fn style_attribute_url_outside_the_book_becomes_none() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let body = r#"<p style="background:url(http://x/y.png)">a</p>"#;
    let id = book(&workspace, "Livro.epub", &chapter_book(body, vec![]));

    let chapter = workspace.epub_chapter(id, 1).unwrap();

    assert_eq!(chapter.html, r#"<p style="background:none">a</p>"#);
}

/// A book whose chapter links `Styles/a.css`, which uses the font at
/// `Fonts/f.otf`, stored as `font`, listed in `encryption.xml` with
/// `algorithm`, in a book whose unique identifier is `identifier`.
fn obfuscated_font_book(font: &[u8], algorithm: &str, identifier: &str) -> Vec<u8> {
    let css = r#"@font-face{src:url(../Fonts/f.otf)}"#;
    let encryption = format!(
        r#"<encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#"><enc:EncryptedData><enc:EncryptionMethod Algorithm="{algorithm}"/><enc:CipherData><enc:CipherReference URI="OEBPS/Fonts/f.otf"/></enc:CipherData></enc:EncryptedData></encryption>"#
    );
    let mut chapter = xhtml("Text/cap.xhtml", "Cap", "<p>a</p>");
    let link = r#"<link rel="stylesheet" href="../Styles/a.css"/></head>"#;
    chapter.content = chapter.content.replace("</head>", link);
    epub(&Book {
        chapters: vec![chapter],
        identifier,
        files: vec![
            ("OEBPS/Styles/a.css", css.as_bytes().to_vec()),
            ("OEBPS/Fonts/f.otf", font.to_vec()),
            ("META-INF/encryption.xml", encryption.into_bytes()),
        ],
        ..Book::default()
    })
}

/// The CSS of the only chapter of `bytes`.
fn css_of(bytes: &[u8]) -> String {
    first_chapter(bytes).css
}

/// The CSS `@font-face` with `OTF` embedded.
fn otf_face() -> String {
    let data = base64_of(OTF);
    format!(r#"@font-face{{src:url("data:font/otf;base64,{data}")}}"#)
}

#[test]
fn idpf_obfuscated_font_is_deobfuscated() {
    // `OTF` XORed with the SHA-1 of the test books' identifier,
    // "urn:uuid:12345678-1234-1234-1234-123456789abc", computed by hand with
    // Python's hashlib: bytes(b ^ sha1(id)[i % 20] for i, b in enumerate(OTF)).
    let font = b"\x8e\x79\x45\x06\x54\x0b\xcf\x92";
    let bytes = obfuscated_font_book(font, "http://www.idpf.org/2008/embedding", "");

    assert_eq!(css_of(&bytes), otf_face());
}

#[test]
fn adobe_obfuscated_font_is_deobfuscated() {
    // `OTF` XORed with the 16 bytes of the test books' UUID,
    // 12345678-1234-1234-1234-123456789abc, computed by hand with Python:
    // bytes(b ^ bytes.fromhex(uuid_hex)[i % 16] for i, b in enumerate(OTF)).
    let font = b"\x5d\x60\x02\x37\x12\x3e\x12\xb4";
    let bytes = obfuscated_font_book(font, "http://ns.adobe.com/pdf/enc#RC", "");

    assert_eq!(css_of(&bytes), otf_face());
}

#[test]
fn font_without_a_derivable_key_is_dropped() {
    let font = b"\x5d\x60\x02\x37\x12\x3e\x12\xb4";
    let bytes = obfuscated_font_book(font, "http://ns.adobe.com/pdf/enc#RC", "isbn:9780000000000");

    assert_eq!(css_of(&bytes), "@font-face{src:none}");
}

#[test]
fn same_book_uses_the_same_font_prefix_in_every_chapter() {
    let style = "<style>@font-face{font-family:Plex;src:none}p{font-family:Plex}</style>";
    let chapters = ["um.xhtml", "dois.xhtml"].map(|href| {
        let mut chapter = xhtml(href, "Cap", "<p>a</p>");
        chapter.content = chapter
            .content
            .replace("</head>", &format!("{style}</head>"));
        chapter
    });
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let bytes = epub(&Book {
        chapters: chapters.into(),
        ..Book::default()
    });
    let id = book(&workspace, "Livro.epub", &bytes);

    let first = workspace.epub_chapter(id, 1).unwrap().css;
    let second = workspace.epub_chapter(id, 2).unwrap().css;

    let family = format!("\"folio-book-{}-Plex\"", &id.simple().to_string()[24..]);
    let expected = format!("@font-face{{font-family:{family};src:none}}p{{font-family:{family}}}");
    assert_eq!((first, second), (expected.clone(), expected));
}
