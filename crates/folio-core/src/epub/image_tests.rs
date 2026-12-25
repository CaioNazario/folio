//! Tests of the images of an EPUB chapter (spec 14, "Imagens").

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::test_books::{Book, epub, xhtml};
use crate::documents::test_docs::write_doc;
use crate::workspace::test_env::TestEnv;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nIHDR";

/// The HTML of a chapter whose `<body>` is `body`, beside `Images/a.png`.
fn html_of(body: &str) -> String {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let bytes = epub(&Book {
        chapters: vec![xhtml("Text/cap.xhtml", "Cap", body)],
        files: vec![("OEBPS/Images/a.png", PNG.to_vec())],
        ..Book::default()
    });
    let path = write_doc(&workspace, "Livro.epub", &bytes);
    let id = workspace.index_file(&path).unwrap().unwrap().id;
    workspace.epub_chapter(id, 1).unwrap().html
}

/// The `src` and `alt` an embedded `Images/a.png` comes out with.
fn embedded(alt: &str) -> String {
    format!(
        r#"src="data:image/png;base64,{}" alt="{alt}""#,
        STANDARD.encode(PNG)
    )
}

#[test]
fn book_image_keeps_its_id_class_style_lang_dir_and_title() {
    let body = r#"<img id="f1" class="eq" src="../Images/a.png" style="width: 19.4em" xml:lang="en" dir="ltr" title="F&amp;m" alt="A"/>"#;

    let html = html_of(body);

    let kept = r#"id="f1" class="eq" style="width: 19.4em" lang="en" dir="ltr" title="F&amp;m""#;
    assert_eq!(html, format!("<img {} {kept}>", embedded("A")));
}

#[test]
fn book_image_drops_the_attributes_that_would_stretch_it() {
    let body =
        r#"<img width="10" class="eq" height="20" src="../Images/a.png" align="left" alt="A"/>"#;

    let html = html_of(body);

    assert_eq!(html, format!(r#"<img {} class="eq">"#, embedded("A")));
}

#[test]
fn book_image_with_a_quoted_angle_bracket_keeps_its_attributes() {
    let body = r#"<img title="a &gt; b src=&quot;x&quot; width=1" src="../Images/a.png" alt="x &gt; y" class="eq"/>"#;

    let html = html_of(body);

    let title = r#"title="a &gt; b src=&quot;x&quot; width=1""#;
    assert_eq!(
        html,
        format!(r#"<img {} {title} class="eq">"#, embedded("x &gt; y"))
    );
}

#[test]
fn book_image_style_address_is_still_resolved_or_dropped() {
    let body = r#"<img src="../Images/a.png" style="background: url(http://x/y.png)" alt="A"/>"#;

    let html = html_of(body);

    let style = r#"style="background: none""#;
    assert_eq!(html, format!("<img {} {style}>", embedded("A")));
}

#[test]
fn placeholder_of_a_book_image_takes_no_attribute() {
    let body =
        r#"<img id="f1" class="eq" src="../Images/falta.png" style="width: 19.4em" alt="A"/>"#;

    let html = html_of(body);

    assert_eq!(html, r#"<span data-folio-image="missing">A</span>"#);
}
