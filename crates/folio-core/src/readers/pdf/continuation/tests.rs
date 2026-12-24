use super::*;
use crate::model::{Block, Inline};
use crate::readers::pdf::lines::lines_of;
use crate::readers::pdf::test_pdf::{Text, pdf, text};
use crate::readers::pdf::{glyphs_of, read_pdf};

/// A page with the same short header over one line of ragged text.
fn page(body: &str) -> Vec<Line> {
    let texts = vec![text("Capítulo", 72.0, 760.0), text(body, 72.0, 700.0)];
    lines_of(glyphs_of(&pdf(&[texts])))
}

#[test]
fn right_edge_of_ragged_text_ignores_a_repeated_header() {
    let bodies = [
        "O programa soma os valores de cada parcela",
        "e guarda o total numa variável que depois",
        "será mostrada a quem pediu a conta inteira,",
        "com os centavos arredondados",
    ];
    let pages: Vec<Vec<Line>> = bodies.iter().map(|body| page(body)).collect();
    let mut ends: Vec<f64> = pages
        .iter()
        .filter_map(|p| Some(last_visible(&p[1])?.end))
        .collect();
    ends.sort_by(|a, b| b.total_cmp(a));
    assert_eq!(right_edge(&pages), ends[2].round() as i64);
}

// Full lines of prose set the right edge of the document.
const OPEN: &str = "A rotina a seguir soma os valores de cada parcela e guarda o total que";
const CLOSED: &str = "o programa mostra na tela ao fim da conta, sem pedir mais nada a quem.";

fn blocks(page: Vec<Text>) -> Vec<Block> {
    read_pdf(&pdf(&[page]), None).unwrap().blocks
}

fn para(text: &str) -> Block {
    Block::Paragraph(vec![Inline::Text(text.to_string())])
}

#[test]
fn read_pdf_splits_paragraphs_at_a_first_line_indent() {
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(CLOSED, 72.0, 686.0),
        text(OPEN, 90.0, 672.0),
        text(CLOSED, 72.0, 658.0),
    ];
    let paragraph = para(&format!("{OPEN} {CLOSED}"));

    assert_eq!(blocks(page), [paragraph.clone(), paragraph]);
}

#[test]
fn read_pdf_keeps_indented_line_of_an_open_sentence() {
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(OPEN, 72.0, 686.0),
        text(OPEN, 90.0, 672.0),
        text(CLOSED, 72.0, 658.0),
    ];
    let paragraph = para(&format!("{OPEN} {OPEN} {OPEN} {CLOSED}"));

    assert_eq!(blocks(page), [paragraph]);
}

#[test]
fn read_pdf_splits_paragraph_after_a_sentence_closed_in_quotes() {
    let quoted = "o programa mostra na tela ao fim da conta, e responde: “nada mais.”";
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(quoted, 72.0, 686.0),
        text(OPEN, 90.0, 672.0),
        text(CLOSED, 72.0, 658.0),
    ];
    let expected = [
        para(&format!("{OPEN} {quoted}")),
        para(&format!("{OPEN} {CLOSED}")),
    ];

    assert_eq!(blocks(page), expected);
}

#[test]
fn read_pdf_splits_indented_paragraphs_of_one_line() {
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(CLOSED, 72.0, 686.0),
        text("“Você vem comigo?”", 90.0, 672.0),
        text("“Agora não posso.”", 90.0, 658.0),
        text("“Então eu espero.”", 90.0, 644.0),
    ];
    let expected = [
        para(&format!("{OPEN} {CLOSED}")),
        para("“Você vem comigo?”"),
        para("“Agora não posso.”"),
        para("“Então eu espero.”"),
    ];

    assert_eq!(blocks(page), expected);
}

#[test]
fn read_pdf_splits_paragraphs_at_a_gap_wider_than_the_leading() {
    // 14 pt between lines, and 17 pt between the paragraphs.
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(CLOSED, 72.0, 686.0),
        text(OPEN, 72.0, 669.0),
        text(CLOSED, 72.0, 655.0),
    ];
    let paragraph = para(&format!("{OPEN} {CLOSED}"));

    assert_eq!(blocks(page), [paragraph.clone(), paragraph]);
}

#[test]
fn read_pdf_keeps_full_line_of_an_open_sentence_after_a_wide_gap() {
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(OPEN, 72.0, 686.0),
        text(OPEN, 72.0, 669.0),
        text(CLOSED, 72.0, 655.0),
    ];
    let paragraph = para(&format!("{OPEN} {OPEN} {OPEN} {CLOSED}"));

    assert_eq!(blocks(page), [paragraph]);
}

#[test]
fn read_pdf_ends_list_item_at_a_paragraph_set_apart() {
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(CLOSED, 72.0, 686.0),
        text("• Primeira, na assinatura.", 72.0, 672.0),
        text(CLOSED, 72.0, 655.0),
    ];
    let item = Block::List {
        ordered: false,
        items: vec![vec![para("Primeira, na assinatura.")]],
    };
    let expected = [para(&format!("{OPEN} {CLOSED}")), item, para(CLOSED)];

    assert_eq!(blocks(page), expected);
}

#[test]
fn read_pdf_keeps_item_whose_line_wraps_left_of_its_text() {
    let page = vec![
        text("• Primeira, na assinatura", 72.0, 700.0),
        text("do contrato.", 72.0, 686.0),
    ];
    let item = Block::List {
        ordered: false,
        items: vec![vec![para("Primeira, na assinatura do contrato.")]],
    };

    assert_eq!(blocks(page), [item]);
}

#[test]
fn read_pdf_keeps_command_after_a_sentence_closed_in_quotes_as_block() {
    let quoted = "o programa mostra na tela ao fim da conta, e que ele chama de “soma.”";
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(quoted, 72.0, 686.0),
        text("git commit -m soma", 72.0, 672.0).mono(),
        text(CLOSED, 72.0, 658.0),
    ];
    let expected = [
        para(&format!("{OPEN} {quoted}")),
        Block::Code {
            language: None,
            text: "git commit -m soma".to_string(),
        },
        para(CLOSED),
    ];

    assert_eq!(blocks(page), expected);
}

#[test]
fn read_pdf_keeps_heading_of_two_indented_lines_whole() {
    let mut title = text("O que muda no contrato.", 72.0, 740.0);
    let mut rest = text("E o que continua igual", 90.0, 720.0);
    (title.size, rest.size) = (18.0, 18.0);
    let page = vec![
        title,
        rest,
        text(OPEN, 72.0, 690.0),
        text(CLOSED, 72.0, 676.0),
    ];
    let heading = Block::Heading {
        level: 1,
        content: vec![Inline::Text(
            "O que muda no contrato. E o que continua igual".to_string(),
        )],
    };

    assert_eq!(blocks(page), [heading, para(&format!("{OPEN} {CLOSED}"))]);
}

#[test]
fn read_pdf_keeps_indented_line_in_its_list_item() {
    // The text of the item starts at 90, and its next line 18 pt further in.
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(CLOSED, 72.0, 686.0),
        text("• ", 72.0, 672.0),
        text("Primeira, na assinatura.", 90.0, 672.0),
        text("Na entrega, a segunda.", 108.0, 658.0),
    ];
    let item = Block::List {
        ordered: false,
        items: vec![vec![para(
            "Primeira, na assinatura. Na entrega, a segunda.",
        )]],
    };

    assert_eq!(blocks(page), [para(&format!("{OPEN} {CLOSED}")), item]);
}

#[test]
fn read_pdf_keeps_item_line_under_its_text_after_a_wide_gap() {
    // 17 pt below the first line of the item, on the margin of its text.
    let page = vec![
        text(OPEN, 72.0, 700.0),
        text(CLOSED, 72.0, 686.0),
        text("• ", 72.0, 672.0),
        text("Primeira, na assinatura.", 90.0, 672.0),
        text("Na entrega, a segunda.", 90.0, 655.0),
    ];
    let item = Block::List {
        ordered: false,
        items: vec![vec![para(
            "Primeira, na assinatura. Na entrega, a segunda.",
        )]],
    };

    assert_eq!(blocks(page), [para(&format!("{OPEN} {CLOSED}")), item]);
}

#[test]
fn read_pdf_does_not_take_a_paragraph_set_in_from_a_heading_as_indented() {
    // The heading hangs 18 pt left of the body.
    let mut title = text("O contrato", 54.0, 730.0);
    title.size = 18.0;
    let page = vec![
        title,
        text(CLOSED, 72.0, 700.0),
        text(CLOSED, 72.0, 686.0),
        text(OPEN, 72.0, 672.0),
        text(CLOSED, 72.0, 658.0),
    ];
    let heading = Block::Heading {
        level: 1,
        content: vec![Inline::Text("O contrato".to_string())],
    };
    let paragraph = para(&format!("{CLOSED} {CLOSED} {OPEN} {CLOSED}"));

    assert_eq!(blocks(page), [heading, paragraph]);
}
