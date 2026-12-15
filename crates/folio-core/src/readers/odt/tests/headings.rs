use super::*;

#[test]
fn text_h_becomes_heading_of_its_outline_level() {
    let body = r#"<text:h text:outline-level="2">Seção</text:h><text:p>Corpo.</text:p>"#;

    assert_eq!(blocks(body), [heading(2, "Seção"), para("Corpo.")]);
}

#[test]
fn heading_without_outline_level_is_level_one() {
    assert_eq!(blocks("<text:h>Título</text:h>"), [heading(1, "Título")]);
}

#[test]
fn heading_above_level_six_is_level_six() {
    let body = r#"<text:h text:outline-level="9">Fundo</text:h>"#;

    assert_eq!(blocks(body), [heading(6, "Fundo")]);
}

#[test]
fn list_header_heading_is_a_heading() {
    let body = r#"<text:list><text:list-header><text:h text:is-list-header="true">Lista</text:h></text:list-header></text:list>"#;

    let expected = Block::List {
        ordered: false,
        items: vec![vec![heading(1, "Lista")]],
    };
    assert_eq!(blocks(body), [expected]);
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
