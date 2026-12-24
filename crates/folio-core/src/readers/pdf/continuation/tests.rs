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

/// A page with these lines, each so many points below the one above.
fn spaced(lines: &[(&str, f64)]) -> Vec<Text> {
    let mut y = 760.0;
    let placed = lines.iter().map(|&(line, gap)| {
        y -= gap;
        text(line, 72.0, y)
    });
    placed.collect()
}

#[test]
fn read_pdf_joins_the_lines_of_a_widely_spaced_paragraph() {
    // 1.82 font sizes between the lines.
    let page = spaced(&[(OPEN, 0.0), (OPEN, 21.84), (OPEN, 21.84), (CLOSED, 21.84)]);
    let paragraph = para(&format!("{OPEN} {OPEN} {OPEN} {CLOSED}"));

    assert_eq!(blocks(page), [paragraph]);
}

#[test]
fn read_pdf_joins_the_lines_of_double_spaced_text() {
    // 2.3 font sizes between the lines.
    let page = spaced(&[(OPEN, 0.0), (OPEN, 27.6), (OPEN, 27.6), (CLOSED, 27.6)]);
    let paragraph = para(&format!("{OPEN} {OPEN} {OPEN} {CLOSED}"));

    assert_eq!(blocks(page), [paragraph]);
}

#[test]
fn read_pdf_splits_widely_spaced_paragraphs_at_a_wider_gap() {
    // A full line ends the first paragraph, 3 font sizes above the next.
    let page = spaced(&[
        (OPEN, 0.0),
        (OPEN, 21.84),
        (OPEN, 21.84),
        (OPEN, 36.0),
        (OPEN, 21.84),
        (CLOSED, 21.84),
    ]);
    let first = para(&format!("{OPEN} {OPEN} {OPEN}"));
    let second = para(&format!("{OPEN} {OPEN} {CLOSED}"));

    assert_eq!(blocks(page), [first, second]);
}

#[test]
fn read_pdf_keeps_short_lines_set_far_apart() {
    let lines = ["Ata da reuniao.", "Lista de presentes.", "Pauta do dia."];
    let full = format!("{OPEN} {CLOSED}");
    // 2.2 font sizes around each paragraph of one line, one of them full;
    // the paragraph at the end has the leading of the text.
    let page = spaced(&[
        (lines[0], 0.0),
        (lines[1], 26.4),
        (lines[2], 26.4),
        (CLOSED, 26.4),
        (lines[0], 26.4),
        (lines[1], 26.4),
        (OPEN, 26.4),
        (OPEN, 14.4),
        (CLOSED, 14.4),
    ]);
    let last = para(&format!("{OPEN} {full}"));
    let short = [lines[0], lines[1], lines[2], CLOSED, lines[0], lines[1]];
    let mut expected: Vec<Block> = short.into_iter().map(para).collect();
    expected.push(last);

    assert_eq!(blocks(page), expected);
}

#[test]
fn read_pdf_keeps_printed_contents_lines_set_far_apart() {
    let entries = [1, 2, 3]
        .map(|page| format!("Capitulo um e a sua historia na casa . . . . . . . . {page}"));
    let lines = entries.each_ref().map(|entry| (entry.as_str(), 21.84));

    let expected = entries.each_ref().map(|entry| para(entry));
    assert_eq!(blocks(spaced(&lines)), expected);
}

#[test]
fn read_pdf_keeps_code_set_far_apart_split() {
    // Code has its own limit: these two lines are 3.5 font sizes apart.
    let mut page = spaced(&[(OPEN, 0.0), (OPEN, 26.4), (CLOSED, 26.4)]);
    let code = "for parcela in parcelas { total += parcela.valor_em_centavos(); }";
    page.push(text(code, 72.0, 640.0).mono());
    page.push(text(code, 72.0, 598.0).mono());

    let found = blocks(page);

    let listings = found.iter().filter(|b| matches!(b, Block::Code { .. }));
    assert_eq!(listings.count(), 2, "{found:?}");
}

#[test]
fn read_pdf_keeps_apart_widely_spaced_lines_with_a_wide_blank() {
    // Contents printed without dots: the page number far from its title.
    let title = "Capitulo um e a sua historia na casa";
    let page: Vec<Text> = [760.0, 738.16, 716.32]
        .into_iter()
        .flat_map(|y| [text(title, 72.0, y), text("12", 440.0, y)])
        .collect();

    let entry = para(&format!("{title} 12"));
    assert_eq!(blocks(page), [entry.clone(), entry.clone(), entry]);
}

/// The line at `y` of a glossary entry: its `term` in bold and `rest`.
fn entry(term: &str, rest: &str, y: f64) -> [Text; 2] {
    [text(term, 72.0, y).bold(), text(rest, 130.0, y)]
}

/// The paragraph of an entry: its `term` in bold and `rest`.
fn defined(term: &str, rest: &str) -> Block {
    Block::Paragraph(vec![
        Inline::Bold(vec![Inline::Text(format!("{term} "))]),
        Inline::Text(rest.to_string()),
    ])
}

const BUG: &str = "An error in a program.";
const COMPILE: &str = "To translate a program.";

#[test]
fn read_pdf_opens_a_paragraph_at_each_bold_term() {
    let page = [entry("bug", BUG, 700.0), entry("compile", COMPILE, 686.0)].concat();
    let expected = [defined("bug", BUG), defined("compile", COMPILE)];

    assert_eq!(blocks(page), expected);
}

#[test]
fn read_pdf_opens_a_paragraph_at_a_bold_term_below_a_hanging_line() {
    let hanging = "found while it runs.";
    let mut page = entry("bug", "An error in a program that is", 700.0).to_vec();
    page.push(text(hanging, 90.0, 686.0));
    page.extend(entry("compile", COMPILE, 672.0));
    let bug = format!("An error in a program that is {hanging}");
    let expected = [defined("bug", &bug), defined("compile", COMPILE)];

    assert_eq!(blocks(page), expected);
}

#[test]
fn read_pdf_keeps_a_paragraph_with_bold_at_the_start_of_a_line() {
    let mut page = vec![text(CLOSED, 72.0, 700.0)];
    page.extend(entry("Atenção:", COMPILE, 686.0));

    let expected = Block::Paragraph(vec![
        Inline::Text(format!("{CLOSED} ")),
        Inline::Bold(vec![Inline::Text("Atenção: ".to_string())]),
        Inline::Text(COMPILE.to_string()),
    ]);
    assert_eq!(blocks(page), [expected]);
}

#[test]
fn read_pdf_keeps_a_bold_term_in_the_middle_of_a_sentence() {
    let open = "A program is turned into another by the";
    let mut page = entry("compile", open, 700.0).to_vec();
    page.extend(entry("compiler", "of its language.", 686.0));

    let expected = Block::Paragraph(vec![
        Inline::Bold(vec![Inline::Text("compile ".to_string())]),
        Inline::Text(format!("{open} ")),
        Inline::Bold(vec![Inline::Text("compiler ".to_string())]),
        Inline::Text("of its language.".to_string()),
    ]);
    assert_eq!(blocks(page), [expected]);
}

#[test]
fn read_pdf_keeps_a_paragraph_wholly_in_bold() {
    let lines = [
        CLOSED,
        "Cada linha deste aviso segue em negrito",
        "até o fim.",
    ];
    let page = (lines.iter().zip([700.0, 686.0, 672.0]))
        .map(|(line, y)| text(line, 72.0, y).bold())
        .collect();

    let bold = lines.map(|line| Inline::Bold(vec![Inline::Text(line.to_string())]));
    let [first, second, third] = bold;
    let space = Inline::Text(" ".to_string());
    let whole = vec![first, space.clone(), second, space, third];
    assert_eq!(blocks(page), [Block::Paragraph(whole)]);
}
