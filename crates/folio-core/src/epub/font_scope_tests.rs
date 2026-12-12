//! Tests of the book's font scoping.

use super::*;

fn scoped(css: &str) -> String {
    scope_fonts(css, "folio-book-ab12cd34")
}

#[test]
fn font_face_family_gets_the_book_prefix() {
    let css = r#"@font-face{font-family:"Plex";src:url("data:font/otf;base64,AA==")}"#;

    assert_eq!(
        scoped(css),
        r#"@font-face{font-family:"folio-book-ab12cd34-Plex";src:url("data:font/otf;base64,AA==")}"#
    );
}

const FACE: &str = r#"@font-face{font-family:Plex;src:none}"#;

#[test]
fn font_family_reference_to_a_book_font_gets_the_prefix() {
    let css = format!(
        "{FACE}p{{font-family:Plex,serif}}h1{{font:italic bold 12px/1.5 Plex, Georgia}}\
         em{{font-family: Georgia , Plex !important}}"
    );

    assert_eq!(
        scoped(&css),
        concat!(
            r#"@font-face{font-family:"folio-book-ab12cd34-Plex";src:none}"#,
            r#"p{font-family:"folio-book-ab12cd34-Plex",serif}"#,
            r#"h1{font:italic bold 12px/1.5 "folio-book-ab12cd34-Plex", Georgia}"#,
            r#"em{font-family: Georgia , "folio-book-ab12cd34-Plex" !important}"#,
        )
    );
}

#[test]
fn generic_and_undeclared_families_are_kept() {
    let css = format!(
        "{FACE}a{{font-family:Georgia,serif,ui-rounded,system-ui}}\
         b{{font:12px sans-serif}}c{{font-family:Plex Mono,monospace}}"
    );

    assert_eq!(
        scoped(&css),
        concat!(
            r#"@font-face{font-family:"folio-book-ab12cd34-Plex";src:none}"#,
            "a{font-family:Georgia,serif,ui-rounded,system-ui}",
            "b{font:12px sans-serif}c{font-family:Plex Mono,monospace}",
        )
    );
}

#[test]
fn quoted_and_escaped_family_names_are_prefixed() {
    let css = r#"@font-face{font-family:'Plex Mono'}@font-face{font-family:\50 lex\ Sans}
a{font-family:"Plex Mono"}b{font-family:Plex\ Mono}c{font-family:Plex Sans}d{font:1em \50lex\ Sans}"#;

    assert_eq!(
        scoped(css),
        concat!(
            r#"@font-face{font-family:"folio-book-ab12cd34-Plex Mono"}"#,
            r#"@font-face{font-family:"folio-book-ab12cd34-Plex Sans"}"#,
            "\n",
            r#"a{font-family:"folio-book-ab12cd34-Plex Mono"}"#,
            r#"b{font-family:"folio-book-ab12cd34-Plex Mono"}"#,
            r#"c{font-family:"folio-book-ab12cd34-Plex Sans"}"#,
            r#"d{font:1em "folio-book-ab12cd34-Plex Sans"}"#,
        )
    );
}

#[test]
fn host_rules_of_the_book_are_dropped() {
    let css = "a{color:red}:host{position:fixed}\
               p,:HOST(.x) b{top:0}@media print{:host-context(body){left:0}i{top:1px}}\
               q{color:blue}";

    assert_eq!(
        scoped(css),
        "a{color:red}@media print{i{top:1px}}q{color:blue}"
    );
}
