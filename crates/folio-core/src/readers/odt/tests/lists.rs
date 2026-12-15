use super::*;

/// A `text:list-style` named `name` whose level 1 is `level_style`.
fn list_style(name: &str, level_style: &str) -> String {
    format!(r#"<text:list-style style:name="{name}">{level_style}</text:list-style>"#)
}

const NUMBER_LEVEL: &str = r#"<text:list-level-style-number text:level="1" style:num-format="1"/>"#;

/// The list block holding one item per paragraph text.
fn list(ordered: bool, items: &[&str]) -> Block {
    Block::List {
        ordered,
        items: items.iter().map(|text| vec![para(text)]).collect(),
    }
}

#[test]
fn list_with_number_level_style_is_ordered() {
    let styles = list_style("L1", NUMBER_LEVEL);
    let body = r#"<text:list text:style-name="L1"><text:list-item><text:p>Um</text:p></text:list-item><text:list-item><text:p>Dois</text:p></text:list-item></text:list>"#;
    assert_eq!(blocks_styled(&styles, body), [list(true, &["Um", "Dois"])]);
}

fn one_item(content: &str) -> String {
    format!(r#"<text:list-item><text:p>{content}</text:p></text:list-item>"#)
}

#[test]
fn list_with_bullet_image_or_no_style_is_unordered() {
    let styles = list_style("B", r#"<text:list-level-style-bullet text:level="1"/>"#)
        + &list_style("I", r#"<text:list-level-style-image text:level="1"/>"#);
    let item = one_item("Um");
    let bodies = [
        format!(r#"<text:list text:style-name="B">{item}</text:list>"#),
        format!(r#"<text:list text:style-name="I">{item}</text:list>"#),
        format!(r#"<text:list>{item}</text:list>"#),
        format!(r#"<text:list text:style-name="Missing">{item}</text:list>"#),
    ];
    for body in bodies {
        assert_eq!(
            blocks_styled(&styles, &body),
            [list(false, &["Um"])],
            "{body}"
        );
    }
}

#[test]
fn list_style_is_found_in_named_styles() {
    let named = list_style("L1", NUMBER_LEVEL);
    let body = format!(
        r#"<text:list text:style-name="L1">{}</text:list>"#,
        one_item("Um")
    );
    assert_eq!(blocks_named(&named, "", &body), [list(true, &["Um"])]);
}

#[test]
fn nested_list_nests_in_its_item() {
    let levels = r#"<text:list-level-style-number text:level="1" style:num-format="1"/><text:list-level-style-bullet text:level="2"/>"#;
    let styles = list_style("L1", levels);
    let inner = format!("<text:list>{}</text:list>", one_item("Filho"));
    let outer = format!(r#"<text:list-item><text:p>Pai</text:p>{inner}</text:list-item>"#);
    let body = format!(
        r#"<text:list text:style-name="L1">{outer}{}</text:list>"#,
        one_item("Irmão")
    );
    let nested = list(false, &["Filho"]);
    let expected = Block::List {
        ordered: true,
        items: vec![vec![para("Pai"), nested], vec![para("Irmão")]],
    };
    assert_eq!(blocks_styled(&styles, &body), [expected]);
}

#[test]
fn list_header_becomes_an_item() {
    let body = r#"<text:list><text:list-header><text:p>Cabeça</text:p></text:list-header><text:list-item><text:p>Um</text:p></text:list-item></text:list>"#;
    assert_eq!(blocks(body), [list(false, &["Cabeça", "Um"])]);
}

#[test]
fn number_level_without_num_format_is_unordered() {
    let none = r#"<text:list-level-style-number text:level="1" style:num-format=""/>"#;
    let missing = r#"<text:list-level-style-number text:level="1"/>"#;
    let item = one_item("Um");
    for (name, level) in [("E", none), ("M", missing)] {
        let styles = list_style(name, level);
        let body = format!(r#"<text:list text:style-name="{name}">{item}</text:list>"#);
        assert_eq!(
            blocks_styled(&styles, &body),
            [list(false, &["Um"])],
            "{name}"
        );
    }
}

#[test]
fn list_numbered_by_its_paragraph_style_is_ordered() {
    let styles = list_style("L1", NUMBER_LEVEL)
        + r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Base"/><style:style style:name="Base" style:family="paragraph" style:list-style-name="L1"/>"#;
    let body = r#"<text:list><text:list-item><text:p text:style-name="P1">Um</text:p></text:list-item></text:list>"#;
    assert_eq!(blocks_styled(&styles, body), [list(true, &["Um"])]);
}

#[test]
fn list_in_a_text_box_does_not_inherit_the_anchor_list() {
    let levels = NUMBER_LEVEL.to_string() + &NUMBER_LEVEL.replace("\"1\" style", "\"2\" style");
    let styles = list_style("L1", &levels);
    let inner =
        r#"<text:list><text:list-item><text:p>Dentro</text:p></text:list-item></text:list>"#;
    let frame = format!("<draw:frame><draw:text-box>{inner}</draw:text-box></draw:frame>");
    let item = format!("<text:list-item><text:p>Fora</text:p>{frame}</text:list-item>");
    let body = format!(r#"<text:list text:style-name="L1">{item}</text:list>"#);

    let blocks = blocks_styled(&styles, &body);

    let nested = list(false, &["Dentro"]);
    let outer = Block::List {
        ordered: true,
        items: vec![vec![para("Fora"), nested]],
    };
    assert_eq!(blocks, [outer]);
}
