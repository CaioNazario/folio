use super::*;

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
fn quotations_paragraphs_become_one_quote() {
    let automatic = r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Quotations"/>"#;
    let body = styled_para("Quotations", "Um.")
        + &styled_para("P1", "Dois.")
        + "<text:p>Fora.</text:p>"
        + &styled_para("Quotations", "Outra.");

    let expected = [
        Block::Quote(vec![para("Um."), para("Dois.")]),
        para("Fora."),
        Block::Quote(vec![para("Outra.")]),
    ];
    assert_eq!(blocks_styled(automatic, &body), expected);
}

#[test]
fn preformatted_paragraphs_become_one_code_block_keeping_spaces() {
    let pre = "Preformatted_20_Text";
    let body = styled_para(pre, "fn<text:s/>main<text:tab/>x")
        + &styled_para(pre, r#"<text:s text:c="4"/>y"#)
        + "<text:p>Fora.</text:p>";

    let code = Block::Code {
        language: None,
        text: "fn main\tx\n    y".to_string(),
    };
    assert_eq!(blocks(&body), [code, para("Fora.")]);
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

#[test]
fn blank_code_piece_beside_a_frame_makes_no_code_block() {
    let text_box = "<draw:frame><draw:text-box><text:p>Caixa</text:p></draw:text-box></draw:frame>";
    let body = pre(&format!("{text_box} ")) + &pre("x");

    let blocks = blocks(&body);

    assert_eq!(blocks, [para("Caixa"), code("x")]);
}
