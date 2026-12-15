use super::*;

#[test]
fn bold_and_italic_spans_become_emphasis() {
    let styles = text_style("T1", r#"fo:font-weight="bold""#)
        + &text_style("T2", r#"fo:font-style="italic""#);
    let body = format!("<text:p>a {} {}</text:p>", span("T1", "b"), span("T2", "c"));

    let expected = Block::Paragraph(vec![text("a "), bold("b"), text(" "), italic("c")]);
    assert_eq!(blocks_styled(&styles, &body), [expected]);
}

#[test]
fn numeric_font_weight_from_600_is_bold() {
    let styles = text_style("T1", r#"fo:font-weight="600""#)
        + &text_style("T2", r#"fo:font-weight="900""#)
        + &text_style("T3", r#"fo:font-weight="500""#);
    let body = format!(
        "<text:p>{}{}{}</text:p>",
        span("T1", "a"),
        span("T3", "b"),
        span("T2", "c")
    );

    let expected = Block::Paragraph(vec![bold("a"), text("b"), bold("c")]);
    assert_eq!(blocks_styled(&styles, &body), [expected]);
}

#[test]
fn oblique_font_style_is_italic() {
    let styles = text_style("T1", r#"fo:font-style="oblique""#);
    let body = format!("<text:p>{}</text:p>", span("T1", "a"));

    assert_eq!(
        blocks_styled(&styles, &body),
        [Block::Paragraph(vec![italic("a")])]
    );
}

#[test]
fn paragraph_style_emphasis_applies_to_its_text() {
    let styles = r#"<style:style style:name="P1" style:family="paragraph"><style:text-properties fo:font-weight="bold"/></style:style>"#;
    let body = r#"<text:p text:style-name="P1">Forte</text:p>"#;

    assert_eq!(
        blocks_styled(styles, body),
        [Block::Paragraph(vec![bold("Forte")])]
    );
}

#[test]
fn neighbor_spans_with_same_emphasis_merge() {
    let styles = text_style("T1", r#"fo:font-weight="bold""#);
    let body = format!("<text:p>{}{}</text:p>", span("T1", "a"), span("T1", "b"));

    assert_eq!(
        blocks_styled(&styles, &body),
        [Block::Paragraph(vec![bold("ab")])]
    );
}
