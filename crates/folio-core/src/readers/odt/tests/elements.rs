use super::*;

#[test]
fn text_a_becomes_link_to_its_href() {
    let body = r##"<text:p>Veja <text:a xlink:href="https://folio.app/x">aqui</text:a> e <text:a xlink:href="#ancora">ali</text:a>.</text:p>"##;

    let link = |target: &str, label: &str| Inline::Link {
        target: target.to_string(),
        content: vec![text(label)],
    };
    let expected = Block::Paragraph(vec![
        text("Veja "),
        link("https://folio.app/x", "aqui"),
        text(" e "),
        link("#ancora", "ali"),
        text("."),
    ]);
    assert_eq!(blocks(body), [expected]);
}

#[test]
fn sections_bookmarks_and_soft_page_breaks_are_transparent() {
    let body = concat!(
        r#"<text:section text:name="S1"><text:p>a</text:p><text:bookmark text:name="x"/>"#,
        "<text:p>b<text:soft-page-break/>c<text:bookmark-start/>d<text:bookmark-end/>",
        r#"<text:reference-mark text:name="r"/></text:p></text:section>"#,
    );

    assert_eq!(blocks(body), [para("a"), para("bcd")]);
}

#[test]
fn fields_show_their_recorded_text() {
    let body = "<text:p>Pág <text:page-number>3</text:page-number> de <text:date>01/02/2020</text:date></text:p>";

    assert_eq!(blocks(body), [para("Pág 3 de 01/02/2020")]);
}

#[test]
fn table_of_contents_body_becomes_paragraphs_and_its_title_a_heading() {
    let body = concat!(
        "<text:table-of-content><text:table-of-content-source>",
        "<text:index-title-template>Modelo</text:index-title-template>",
        "</text:table-of-content-source><text:index-body><text:index-title>",
        r#"<text:p text:style-name="Contents_20_Heading">Sumário</text:p></text:index-title>"#,
        "<text:p>Cap 1<text:tab/>3</text:p></text:index-body></text:table-of-content>",
    );

    assert_eq!(blocks(body), [heading(1, "Sumário"), para("Cap 1 3")]);
}

#[test]
fn notes_annotations_and_tracked_changes_are_not_text() {
    let body = concat!(
        "<text:tracked-changes><text:changed-region><text:deletion>",
        "<text:p>Apagado</text:p></text:deletion></text:changed-region></text:tracked-changes>",
        r#"<text:p>A<text:note text:note-class="footnote"><text:note-citation>1</text:note-citation>"#,
        "<text:note-body><text:p>Nota</text:p></text:note-body></text:note>B",
        "<office:annotation><dc:creator>x</dc:creator><text:p>Comentário</text:p></office:annotation>",
        "C</text:p>",
    );

    assert_eq!(blocks(body), [para("ABC")]);
}

#[test]
fn unknown_elements_are_crossed_keeping_their_children() {
    let body = concat!(
        "<text:mystery><text:p>a<text:odd>b<text:span>c</text:span></text:odd></text:p></text:mystery>",
        "<text:p>d</text:p>",
    );

    assert_eq!(blocks(body), [para("abc"), para("d")]);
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
