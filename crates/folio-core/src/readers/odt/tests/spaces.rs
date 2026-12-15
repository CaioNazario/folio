use super::*;

#[test]
fn xml_whitespace_collapses_to_one_space() {
    let body = "<text:p>  Um   dois\n\t  três </text:p>";

    assert_eq!(blocks(body), [para("Um dois três ")]);
}

#[test]
fn text_s_inserts_c_spaces_capped_at_a_thousand() {
    let body = r#"<text:p>a<text:s/>b</text:p><text:p>a<text:s text:c="3"/>b</text:p><text:p>a<text:s text:c="5000"/>b</text:p>"#;

    let expected = [
        para("a b"),
        para("a   b"),
        para(&format!("a{}b", " ".repeat(1000))),
    ];
    assert_eq!(blocks(body), expected);
}

#[test]
fn text_tab_becomes_one_space() {
    assert_eq!(blocks("<text:p>a<text:tab/>b</text:p>"), [para("a b")]);
}

#[test]
fn line_break_becomes_a_line_break() {
    let body = "<text:p>a<text:line-break/>b</text:p>";

    let expected = Block::Paragraph(vec![text("a"), Inline::LineBreak, text("b")]);
    assert_eq!(blocks(body), [expected]);
}

#[test]
fn non_breaking_and_unicode_spaces_are_kept() {
    let body = "<text:p>a\u{a0}\u{a0}b \u{2003}\u{3000}c</text:p>";

    assert_eq!(blocks(body), [para("a\u{a0}\u{a0}b \u{2003}\u{3000}c")]);
}
