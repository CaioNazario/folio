//! Tests of the XHTML of the blocks.

use super::tests::{book, chapter, paragraph, part, written};
use super::*;
use crate::model::Inline;
use crate::readers::Package;

fn text(text: &str) -> Inline {
    Inline::Text(text.to_string())
}

/// The XHTML of the only chapter, titled "Um", of a book with `blocks`.
fn xhtml(blocks: Vec<Block>) -> String {
    let bytes = written(book(vec![chapter("Um", blocks)]));
    part(&bytes, "EPUB/chapter-001.xhtml")
}

/// What `blocks` become inside the `<body>`.
fn body(blocks: Vec<Block>) -> String {
    let document = xhtml(blocks);
    let body = document.split_once("<body>").map_or("", |(_, rest)| rest);
    body.trim_end_matches("</body></html>").to_string()
}

fn every_text_block() -> Vec<Block> {
    let heading = |level| Block::Heading {
        level,
        content: vec![text("T")],
    };
    let inline = Block::Paragraph(vec![
        Inline::Bold(vec![text("forte")]),
        Inline::Italic(vec![text("leve")]),
        Inline::Code("x".to_string()),
        Inline::LineBreak,
    ]);
    let start = [heading(1), heading(6), inline];
    start.into_iter().chain(containers()).collect()
}

/// Lists, a quote and a table, and the two breaks.
fn containers() -> [Block; 6] {
    let list = |ordered, item: &str| Block::List {
        ordered,
        items: vec![vec![paragraph(item)]],
    };
    let table = Block::Table {
        rows: vec![vec![vec![text("a")], vec![text("b")]]],
    };
    let quote = Block::Quote(vec![paragraph("q")]);
    let lists = [list(true, "um"), list(false, "dois")];
    let [ordered, bulleted] = lists;
    [
        ordered,
        bulleted,
        quote,
        table,
        Block::Separator,
        Block::PageBreak,
    ]
}

const EVERY_BODY: &str = concat!(
    "<h1>T</h1><h6>T</h6>",
    "<p><strong>forte</strong><em>leve</em><code>x</code><br/></p>",
    "<ol><li><p>um</p></li></ol><ul><li><p>dois</p></li></ul>",
    "<blockquote><p>q</p></blockquote>",
    "<table><tr><td>a</td><td>b</td></tr></table><hr/>",
);

const EMPTY_CHAPTER: &str = concat!(
    r#"<?xml version="1.0" encoding="UTF-8"?>"#,
    r#"<html xmlns="http://www.w3.org/1999/xhtml" lang="pt-BR" xml:lang="pt-BR">"#,
    r#"<head><title>Um</title><link rel="stylesheet" type="text/css" href="style.css"/></head>"#,
    "<body></body></html>",
);

#[test]
fn write_epub_writes_each_block_as_xhtml() {
    let bytes = written(book(vec![chapter("Um", Vec::new())]));

    assert_eq!(body(every_text_block()), EVERY_BODY);
    assert_eq!(part(&bytes, "EPUB/chapter-001.xhtml"), EMPTY_CHAPTER);
    let css = part(&bytes, "EPUB/style.css");
    assert!(css.contains("white-space: pre-wrap"), "{css}");
    let opf = part(&bytes, "EPUB/package.opf");
    let style = r#"href="style.css" media-type="text/css""#;
    assert!(opf.contains(style), "{opf}");
}

#[test]
fn write_epub_keeps_spaces_and_line_breaks_of_code() {
    let code = Block::Code {
        language: Some("go".to_string()),
        text: "func a() {\n\tb()  // c\n\n    d()\n}".to_string(),
    };

    let written = body(vec![code]);

    assert_eq!(
        written,
        "<pre><code>func a() {\n\tb()  // c\n\n    d()\n}</code></pre>"
    );
}

/// A book whose title, paragraph, code and language are full of markup.
fn markup_book() -> Book {
    let paragraph = Block::Paragraph(vec![text("1 < 2 & <i>"), Inline::Code("a<b".into())]);
    let code = Block::Code {
        language: None,
        text: "</code> &amp;".to_string(),
    };
    let mut book = book(vec![chapter("A <b> & c", vec![paragraph, code])]);
    book.language = r#"pt" x=""#.to_string();
    book
}

#[test]
fn write_epub_escapes_markup_in_text_and_attributes() {
    let document = part(&written(markup_book()), "EPUB/chapter-001.xhtml");

    let expected = [
        r#"lang="pt&quot; x=&quot;""#,
        "<title>A &lt;b&gt; &amp; c</title>",
        "<p>1 &lt; 2 &amp; &lt;i&gt;<code>a&lt;b</code></p>",
        "<pre><code>&lt;/code&gt; &amp;amp;</code></pre>",
    ];
    for piece in expected {
        assert!(document.contains(piece), "{piece} in {document}");
    }
}

const DIRTY: &str = "a\u{0}b\u{b}c\u{1f}d\u{fffe}e\u{ffff}\tf";
const CLEAN: &str = "a\u{fffd}b\u{fffd}c\u{fffd}d\u{fffd}e\u{fffd}\tf";

/// The XML files of a book with forbidden characters everywhere.
fn dirty_documents() -> String {
    let mut book = book(vec![chapter(DIRTY, vec![paragraph(DIRTY)])]);
    book.title = DIRTY.to_string();
    book.language = DIRTY.to_string();
    book.metadata.author = Some(DIRTY.to_string());
    book.metadata.keywords = vec![DIRTY.to_string()];
    let bytes = written(book);
    let parts = ["chapter-001.xhtml", "nav.xhtml", "package.opf"];
    parts
        .map(|name| part(&bytes, &format!("EPUB/{name}")))
        .concat()
}

#[test]
fn write_epub_replaces_characters_xml_forbids() {
    let document = dirty_documents();

    let forbidden = "\u{0}\u{b}\u{1f}\u{fffe}\u{ffff}";
    assert_eq!(document.chars().find(|c| forbidden.contains(*c)), None);
    let pieces = [
        format!("<p>{CLEAN}</p>"),
        format!("<title>{CLEAN}</title>"),
        format!(r#"lang="{CLEAN}""#),
        format!(r#"<a href="chapter-001.xhtml">{CLEAN}</a>"#),
        format!("<dc:title>{CLEAN}</dc:title>"),
        format!("<dc:creator>{CLEAN}</dc:creator>"),
        format!("<dc:subject>{CLEAN}</dc:subject>"),
    ];
    for piece in pieces {
        assert!(document.contains(&piece), "{piece:?} in {document:?}");
    }
}

fn link(target: &str, content: Vec<Inline>) -> Inline {
    Inline::Link {
        target: target.to_string(),
        content,
    }
}

/// A web link holding another, then links to each kind of target.
fn every_link() -> Vec<Block> {
    let inner = link("https://b.example", vec![text("dentro")]);
    let outer = link(
        "http://a.example/?x=1&y=2",
        vec![text("fora "), Inline::Bold(vec![inner])],
    );
    let others = [
        "HTTPS://c.example",
        "mailto:a@example.org",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "#secao",
        "capitulo.md",
    ];
    let mut content = vec![outer];
    content.extend(others.map(|target| link(target, vec![text("t")])));
    vec![Block::Paragraph(content)]
}

#[test]
fn write_epub_links_only_to_web_and_mail_addresses() {
    let written = body(every_link());

    assert_eq!(
        written,
        concat!(
            r#"<p><a href="http://a.example/?x=1&amp;y=2">fora <strong>dentro</strong></a>"#,
            r#"<a href="HTTPS://c.example">t</a><a href="mailto:a@example.org">t</a>tttt</p>"#,
        )
    );
}

fn image(mime: &str, bytes: &[u8], alt: &str) -> Block {
    Block::Image {
        bytes: bytes.to_vec(),
        mime: mime.to_string(),
        alt: alt.to_string(),
    }
}

const IMAGES: [(&str, &str); 5] = [
    ("image/png", "png"),
    ("image/jpeg", "jpg"),
    ("image/gif", "gif"),
    ("image/webp", "webp"),
    ("image/svg+xml", "svg"),
];

/// A book with the first of `IMAGES` in one chapter and the others in the
/// next; each image's bytes are its extension.
fn gallery() -> Book {
    let first = vec![image("image/png", b"png", "a \"b\" & <c>")];
    let others = IMAGES[1..].iter();
    let rest = others.map(|(mime, name)| image(mime, name.as_bytes(), ""));
    book(vec![chapter("Um", first), chapter("Dois", rest.collect())])
}

/// The package of `bytes` holds each of `IMAGES`, listed in the manifest.
fn assert_every_image_is_stored(bytes: &[u8]) {
    let mut package = Package::open(bytes).unwrap();
    let opf = part(bytes, "EPUB/package.opf");
    for (number, (mime, name)) in (1..).zip(IMAGES) {
        let href = format!("images/image-{number:03}.{name}");
        let stored = package.bytes(&format!("EPUB/{href}")).unwrap();
        assert_eq!(stored.as_deref(), Some(name.as_bytes()), "{href}");
        let item = format!(r#"href="{href}" media-type="{mime}""#);
        assert!(opf.contains(&item), "{item} in {opf}");
    }
}

#[test]
fn write_epub_embeds_images_with_their_bytes() {
    let bytes = written(gallery());

    assert_every_image_is_stored(&bytes);
    let first = part(&bytes, "EPUB/chapter-001.xhtml");
    let figure = r#"<figure><img src="images/image-001.png" alt="a &quot;b&quot; &amp; &lt;c&gt;"/></figure>"#;
    assert!(first.contains(figure), "{first}");
    let second = part(&bytes, "EPUB/chapter-002.xhtml");
    let last = r#"<img src="images/image-005.svg" alt=""/>"#;
    assert!(second.contains(last), "{second}");
}

#[test]
fn write_epub_shows_the_alt_text_of_an_unsupported_image() {
    let blocks = vec![
        image("image/tiff", b"t", "Planta <1>"),
        image("image/bmp", b"b", ""),
    ];

    let written = body(blocks);

    assert_eq!(written, "<p>[Planta &lt;1&gt;]</p>");
}
