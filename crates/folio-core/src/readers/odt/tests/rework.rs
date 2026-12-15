use super::{blocks, para, text};
use crate::model::Block;

#[test]
fn non_breaking_and_unicode_spaces_are_kept() {
    let body = "<text:p>a\u{a0}\u{a0}b \u{2003}\u{3000}c</text:p>";

    assert_eq!(blocks(body), [para("a\u{a0}\u{a0}b \u{2003}\u{3000}c")]);
}

#[test]
fn shapes_and_forms_are_not_text() {
    let body = concat!(
        "<text:p>A<draw:custom-shape><text:p>Caixa</text:p></draw:custom-shape>",
        "<draw:line/><draw:g><draw:rect><text:p>Rect</text:p></draw:rect></draw:g>B</text:p>",
        "<office:forms><form:form><form:text><text:p>Campo</text:p></form:text></form:form></office:forms>",
        "<text:p>C</text:p>",
    );

    assert_eq!(blocks(body), [para("AB"), para("C")]);
}

#[test]
fn huge_outline_level_is_level_six() {
    let body = r#"<text:h text:outline-level="300">Fundo</text:h>"#;

    let expected = Block::Heading {
        level: 6,
        content: vec![text("Fundo")],
    };
    assert_eq!(blocks(body), [expected]);
}

fn pre(content: &str) -> String {
    format!(r#"<text:p text:style-name="Preformatted_20_Text">{content}</text:p>"#)
}

fn code(text: &str) -> Block {
    Block::Code {
        language: None,
        text: text.to_string(),
    }
}

#[test]
fn blank_preformatted_paragraph_is_a_blank_code_line() {
    let body = pre("fn a() {}") + &pre("") + &pre(r#"<text:s text:c="4"/>"#) + &pre("fn b() {}");

    assert_eq!(blocks(&body), [code("fn a() {}\n\n    \nfn b() {}")]);
}

#[test]
fn runs_split_by_an_empty_paragraph_stay_apart() {
    let quote = r#"<text:p text:style-name="Quotations">q</text:p>"#;
    let body = pre("a") + "<text:p/>" + &pre("b") + quote + "<text:p> </text:p>" + quote;

    let expected = [
        code("a"),
        code("b"),
        Block::Quote(vec![para("q")]),
        Block::Quote(vec![para("q")]),
    ];
    assert_eq!(blocks(&body), expected);
}
