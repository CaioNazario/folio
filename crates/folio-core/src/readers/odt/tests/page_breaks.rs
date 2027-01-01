use super::{blocks_styled, heading, para};
use crate::model::Block;

pub(super) const BEFORE: &str = r#"<style:style style:name="PB" style:family="paragraph"><style:paragraph-properties fo:break-before="page"/></style:style>"#;
const AFTER: &str = r#"<style:style style:name="PA" style:family="paragraph"><style:paragraph-properties fo:break-after="page"/></style:style>"#;

fn blocks(styles: &str, body: &str) -> Vec<Block> {
    blocks_styled(&(BEFORE.to_string() + AFTER + styles), body)
}

const BEFORE_BODY: &str = concat!(
    r#"<text:p text:style-name="PB">Capa</text:p>"#,
    r#"<text:p>Um</text:p>"#,
    r#"<text:p text:style-name="PB">Dois</text:p>"#,
    r#"<text:h text:outline-level="1" text:style-name="PB">Três</text:h>"#,
    r#"<text:p text:style-name="PA">Quatro</text:p>"#,
    r#"<text:p text:style-name="PB">Cinco</text:p>"#,
    r#"<text:p text:style-name="PB"/>"#,
    r#"<text:p text:style-name="PB">Seis</text:p>"#,
);

fn before_blocks() -> Vec<Block> {
    let page = Block::PageBreak;
    let first = [para("Capa"), para("Um"), page.clone(), para("Dois")];
    let second = [page.clone(), heading(1, "Três"), para("Quatro")];
    let third = [page.clone(), para("Cinco"), page, para("Seis")];
    [first.as_slice(), &second, &third].concat()
}

#[test]
fn break_before_page_adds_a_page_break_except_at_start_or_after_another() {
    assert_eq!(blocks("", BEFORE_BODY), before_blocks());
}

#[test]
fn break_after_page_adds_a_page_break_except_at_the_end() {
    let body = concat!(
        r#"<text:p text:style-name="PA">Um</text:p>"#,
        r#"<text:h text:outline-level="2" text:style-name="PA">Dois</text:h>"#,
        r#"<text:p text:style-name="PA">Três</text:p>"#,
    );

    let expected = [
        para("Um"),
        Block::PageBreak,
        heading(2, "Dois"),
        Block::PageBreak,
        para("Três"),
    ];
    assert_eq!(blocks("", body), expected);
}

#[test]
fn page_breaks_inside_lists_and_text_boxes_are_dropped() {
    let item = r#"<text:list-item><text:p text:style-name="PB">Item</text:p></text:list-item>"#;
    let text_box = r#"<draw:frame><draw:text-box><text:p text:style-name="PA">Caixa</text:p></draw:text-box></draw:frame>"#;
    let body =
        format!("<text:p>Um</text:p><text:list>{item}</text:list>{text_box}<text:p>Dois</text:p>");

    let blocks = blocks("", &body);

    let list = Block::List {
        ordered: false,
        items: vec![vec![para("Item")]],
    };
    assert_eq!(blocks, [para("Um"), list, para("Caixa"), para("Dois")]);
}

#[test]
fn index_title_page_break_adds_a_page_break() {
    let title =
        r#"<text:index-title><text:p text:style-name="PB">Sumário</text:p></text:index-title>"#;
    let body = format!(
        "<text:p>Capa</text:p><text:table-of-content><text:index-body>{title}</text:index-body></text:table-of-content>"
    );

    let blocks = blocks("", &body);

    assert_eq!(
        blocks,
        [para("Capa"), Block::PageBreak, heading(1, "Sumário")]
    );
}
