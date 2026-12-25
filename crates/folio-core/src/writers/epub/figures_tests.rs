//! Tests of the figures: an image, its caption and its text.

use std::io::Cursor;

use super::tests::{book, chapter, paragraph, part, written};
use super::*;
use crate::model::Inline;

/// What `blocks` become inside the `<body>` of a book in `language`.
fn body_in(language: &str, blocks: Vec<Block>) -> String {
    let mut book = book(vec![chapter("Um", blocks)]);
    book.language = language.to_string();
    body_of(&written(book))
}

fn body(blocks: Vec<Block>) -> String {
    body_in("pt-BR", blocks)
}

fn image(alt: &str) -> Block {
    Block::Image {
        bytes: b"png".to_vec(),
        mime: "image/png".to_string(),
        alt: alt.to_string(),
    }
}

/// The `<img>` of the image number `number`, with the alternative text `alt`.
fn img(number: usize, alt: &str) -> String {
    format!(r#"<img src="images/image-{number:03}.png" alt="{alt}"/>"#)
}

#[test]
fn write_epub_puts_the_caption_below_an_image_in_its_figure() {
    let written = body(vec![image(""), paragraph("Figure 1.2: A tree")]);

    let caption = "<figcaption>Figure 1.2: A tree</figcaption>";
    assert_eq!(written, format!("<figure>{}{caption}</figure>", img(1, "")));
}

#[test]
fn write_epub_puts_the_caption_above_an_image_in_its_figure() {
    let written = body(vec![paragraph("Figure 1.2: A tree"), image("")]);

    let caption = "<figcaption>Figure 1.2: A tree</figcaption>";
    assert_eq!(written, format!("<figure>{caption}{}</figure>", img(1, "")));
}

#[test]
fn write_epub_keeps_the_emphasis_of_a_caption() {
    let caption = Block::Paragraph(vec![
        Inline::Bold(vec![Inline::Text("Figure 2".to_string())]),
        Inline::Text(": the ".to_string()),
        Inline::Italic(vec![Inline::Text("big".to_string())]),
        Inline::Text(" ".to_string()),
        Inline::Code("tree".to_string()),
        Inline::Link {
            target: "http://a.example".to_string(),
            content: vec![Inline::Text("source".to_string())],
        },
    ]);

    let written = body(vec![image(""), caption]);

    let caption = concat!(
        "<figcaption><strong>Figure 2</strong>: the <em>big</em> <code>tree</code>",
        r#"<a href="http://a.example">source</a></figcaption>"#,
    );
    assert_eq!(written, format!("<figure>{}{caption}</figure>", img(1, "")));
}

#[test]
fn write_epub_gives_each_image_its_own_caption() {
    let below = body(vec![
        image(""),
        paragraph("Figure 1: a"),
        image(""),
        paragraph("Figure 2: b"),
    ]);
    let above = body(vec![
        paragraph("Figure 1: a"),
        image(""),
        paragraph("Figure 2: b"),
        image(""),
    ]);

    let caption = |text: &str| format!("<figcaption>{text}</figcaption>");
    let (one, two) = (caption("Figure 1: a"), caption("Figure 2: b"));
    let (first, second) = (img(1, ""), img(2, ""));
    let expected = format!("<figure>{first}{one}</figure><figure>{second}{two}</figure>");
    assert_eq!(below, expected);
    let expected = format!("<figure>{one}{first}</figure><figure>{two}{second}</figure>");
    assert_eq!(above, expected);
}

#[test]
fn write_epub_keeps_a_paragraph_beside_an_image_out_of_its_figure() {
    let written = body(vec![
        paragraph("A common paragraph."),
        image(""),
        paragraph("Figure 1.2 shows a tree."),
    ]);

    let expected = format!(
        "<p>A common paragraph.</p><figure>{}</figure><p>Figure 1.2 shows a tree.</p>",
        img(1, "")
    );
    assert_eq!(written, expected);
}

/// A book of one chapter with `blocks`, and `contents` and `pages`.
fn paged(blocks: Vec<Block>, contents: Contents, pages: Vec<PageStart>) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    let book = book(vec![chapter("Um", blocks)]);
    write_paged_epub(book, contents, pages, &mut out).unwrap();
    out.into_inner()
}

fn body_of(bytes: &[u8]) -> String {
    let document = part(bytes, "EPUB/chapter-001.xhtml");
    let body = document.split_once("<body>").map_or("", |(_, rest)| rest);
    body.trim_end_matches("</body></html>").to_string()
}

#[test]
fn write_epub_keeps_a_caption_apart_across_a_page_start() {
    let pages = vec![PageStart {
        label: "2".to_string(),
        chapter: 0,
        before: 1,
    }];
    let blocks = vec![image(""), paragraph("Figure 1: a")];

    let written = body_of(&paged(blocks, Contents::default(), pages));

    let page = concat!(
        r#"<div epub:type="pagebreak" role="doc-pagebreak" "#,
        r#"id="page-2" aria-label="2"></div>"#,
    );
    let figure = format!("<figure>{}</figure>", img(1, ""));
    assert_eq!(written, format!("{figure}{page}<p>Figure 1: a</p>"));
}

#[test]
fn write_epub_keeps_a_caption_apart_across_a_mark() {
    let contents = Contents {
        toc: vec![TocItem {
            label: "Caption".to_string(),
            level: 1,
            chapter: 0,
            mark: Some("here".to_string()),
        }],
        marks: vec![Mark {
            id: "here".to_string(),
            chapter: 0,
            before: 1,
        }],
    };
    let blocks = vec![image(""), paragraph("Figure 1: a")];

    let bytes = paged(blocks, contents, Vec::new());

    let figure = format!("<figure>{}</figure>", img(1, ""));
    let expected = format!(r#"{figure}<p id="here">Figure 1: a</p>"#);
    assert_eq!(body_of(&bytes), expected);
    let nav = part(&bytes, "EPUB/nav.xhtml");
    assert!(nav.contains(r#"href="chapter-001.xhtml#here""#), "{nav}");
}

#[test]
fn write_epub_shows_the_text_of_an_image_below_its_figure() {
    let written = body(vec![image("a & b\n<c> \"d\""), paragraph("Figure 1: a")]);

    let text = concat!(
        "</figure><details><summary>Texto da imagem</summary>",
        "<p>a &amp; b<br/>&lt;c&gt; &quot;d&quot;</p></details>",
    );
    assert!(written.starts_with("<figure><img "), "{written}");
    assert!(written.ends_with(text), "{written}");
}

#[test]
fn write_epub_shows_no_text_for_an_image_with_one_line_of_it() {
    let written = body(vec![image("uma linha"), image("outra\n")]);

    let first = img(1, "uma linha");
    assert!(
        written.starts_with(&format!("<figure>{first}</figure><figure>")),
        "{written}"
    );
    assert!(!written.contains("<details>"), "{written}");
}

#[test]
fn write_epub_names_the_text_of_an_image_in_the_language_of_the_book() {
    let cases = [
        ("pt-BR", "Texto da imagem"),
        ("en", "Text in the image"),
        ("es-ES", "Texto de la imagen"),
        ("fr", "Texte de l’image"),
        ("de-DE", "Text im Bild"),
        ("it", "Testo dell’immagine"),
        ("ja", "Text in the image"),
    ];

    for (language, label) in cases {
        let written = body_in(language, vec![image("a\nb")]);

        let summary = format!("<summary>{label}</summary>");
        assert!(written.contains(&summary), "{language}: {written}");
    }
}

#[test]
fn write_epub_keeps_the_caption_of_an_unsupported_image_as_a_paragraph() {
    let unsupported = Block::Image {
        bytes: b"bmp".to_vec(),
        mime: "image/bmp".to_string(),
        alt: "a drawing".to_string(),
    };

    let written = body(vec![unsupported, paragraph("Figure 1: a")]);

    assert_eq!(written, "<p>[a drawing]</p><p>Figure 1: a</p>");
}
