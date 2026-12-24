use crate::model::{Block, Inline};
use crate::readers::pdf::read_pdf;
use crate::readers::pdf::test_pdf::{Text, pdf, text};

/// The blocks of a page that shows `texts`.
fn blocks_of_page(texts: Vec<Text>) -> Vec<Block> {
    read_pdf(&pdf(&[texts]), None).unwrap().blocks
}

fn plain(text: &str) -> Inline {
    Inline::Text(text.to_string())
}

fn code(text: &str) -> Inline {
    Inline::Code(text.to_string())
}

#[test]
fn read_pdf_turns_monospaced_run_into_inline_code() {
    let line = vec![
        text("A chamada ", 72.0, 700.0),
        text("read_line()", 136.0, 700.0).mono(),
        text(" devolve o que foi digitado.", 216.0, 700.0),
    ];
    let content = vec![
        plain("A chamada "),
        code("read_line()"),
        plain(" devolve o que foi digitado."),
    ];
    assert_eq!(blocks_of_page(line), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_space_between_code_runs_inside_code() {
    // A space of the prose font splits the first pair; the end of the line
    // splits the second, after a space drawn in the code font.
    let page = vec![
        text("Rode ", 72.0, 700.0),
        text("cargo", 104.0, 700.0).mono(),
        text(" ", 140.0, 700.0),
        text("build ", 143.3, 700.0).mono(),
        text("e depois", 72.0, 686.0),
        text("cargo ", 124.0, 686.0).mono(),
        text("test", 72.0, 672.0).mono(),
        text(" no projeto.", 100.8, 672.0),
    ];
    let content = vec![
        plain("Rode "),
        code("cargo build"),
        plain(" e depois "),
        code("cargo test"),
        plain(" no projeto."),
    ];
    assert_eq!(blocks_of_page(page), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_emphasis_around_inline_code() {
    let line = vec![
        text("Rode ", 72.0, 700.0),
        text("cargo", 104.0, 700.0).mono_bold(),
        text(" ", 140.0, 700.0),
        text("build", 143.3, 700.0).mono_bold(),
        text(" agora.", 179.3, 700.0),
    ];
    let content = vec![
        plain("Rode "),
        Inline::Bold(vec![code("cargo build")]),
        plain(" agora."),
    ];
    assert_eq!(blocks_of_page(line), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_lone_monospaced_word_as_inline_code() {
    let page = vec![
        text("O arquivo de ajustes fica na raiz do projeto.", 72.0, 700.0),
        text("config.toml", 72.0, 660.0).mono(),
        text("Ele diz onde os dados ficam guardados.", 72.0, 620.0),
    ];
    let blocks = [
        Block::Paragraph(vec![plain("O arquivo de ajustes fica na raiz do projeto.")]),
        Block::Paragraph(vec![code("config.toml")]),
        Block::Paragraph(vec![plain("Ele diz onde os dados ficam guardados.")]),
    ];
    assert_eq!(blocks_of_page(page), blocks);
}

#[test]
fn read_pdf_keeps_one_emphasis_around_text_and_code() {
    let line = vec![
        text("Use ", 72.0, 700.0).bold(),
        text("cargo", 97.3, 700.0).mono_bold(),
        text(" agora", 133.3, 700.0).bold(),
    ];
    let content = vec![plain("Use "), code("cargo"), plain(" agora")];
    let bold = Block::Paragraph(vec![Inline::Bold(content)]);
    assert_eq!(blocks_of_page(line), [bold]);
}

#[test]
fn read_pdf_keeps_emphasis_of_lone_monospaced_word() {
    let page = vec![
        text("O arquivo de ajustes fica na raiz do projeto.", 72.0, 700.0),
        text("config.toml", 72.0, 660.0).mono_bold(),
        text("Ele diz onde os dados ficam guardados.", 72.0, 620.0),
    ];
    let blocks = [
        Block::Paragraph(vec![plain("O arquivo de ajustes fica na raiz do projeto.")]),
        Block::Paragraph(vec![Inline::Bold(vec![code("config.toml")])]),
        Block::Paragraph(vec![plain("Ele diz onde os dados ficam guardados.")]),
    ];
    assert_eq!(blocks_of_page(page), blocks);
}

#[test]
fn read_pdf_turns_soft_hyphen_of_inline_code_into_hyphen() {
    // The soft hyphen of the prose font is not a hyphen the page shows.
    let line = vec![
        text("Use ", 72.0, 700.0),
        text("ls \u{ad}color", 97.0, 700.0).mono(),
        text(" na pala\u{ad}vra.", 169.0, 700.0),
    ];
    let content = vec![
        plain("Use "),
        code("ls -color"),
        plain(" na pala\u{ad}vra."),
    ];
    assert_eq!(blocks_of_page(line), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_space_after_inline_code_ending_in_hyphen() {
    // `--pre-` + `fix` is code split at its hyphen; the prose after `i--` is not.
    let page = vec![
        text("Use ", 72.0, 700.0),
        text("i--", 97.0, 700.0).mono(),
        text("para ler e rode ", 72.0, 686.0),
        text("--pre-", 170.0, 686.0).mono(),
        text("fix", 72.0, 672.0).mono(),
        text(" no projeto.", 93.6, 672.0),
    ];
    let content = vec![
        plain("Use "),
        code("i--"),
        plain(" para ler e rode "),
        code("--pre-fix"),
        plain(" no projeto."),
    ];
    assert_eq!(blocks_of_page(page), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_paragraph_whose_line_starts_with_smaller_code() {
    // 10 pt code at the start of a line of 12 pt prose.
    let page = vec![
        text("Para ler o que foi digitado, chame", 72.0, 700.0),
        text("read_line()", 72.0, 686.0).mono().size(10.0),
        text(" e guarde o texto.", 138.0, 686.0),
        text("Depois o programa segue.", 72.0, 672.0),
    ];
    let content = vec![
        plain("Para ler o que foi digitado, chame "),
        code("read_line()"),
        plain(" e guarde o texto. Depois o programa segue."),
    ];
    assert_eq!(blocks_of_page(page), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_wrapped_inline_code_in_paragraph() {
    // The second line is nothing but code, in the middle of a sentence.
    let page = vec![
        text(
            "O texto tem um método parecido com o que vimos, chamado",
            72.0,
            700.0,
        ),
        text("lastIndexOf", 72.0, 686.0).mono().size(10.0),
        text("que procura do fim para o começo.", 72.0, 672.0),
    ];
    let content = vec![
        plain("O texto tem um método parecido com o que vimos, chamado "),
        code("lastIndexOf"),
        plain(" que procura do fim para o começo."),
    ];
    assert_eq!(blocks_of_page(page), [Block::Paragraph(content)]);
}

/// A paragraph of `prose` followed by the code block of the tests below.
fn prose_then_code(prose: &str) -> [Block; 2] {
    let code = Block::Code {
        language: None,
        text: "let total = 0;".to_string(),
    };
    [Block::Paragraph(vec![plain(prose)]), code]
}

#[test]
fn read_pdf_keeps_code_block_after_short_line_of_prose() {
    // The last line of prose ends far from the right edge.
    let page = vec![
        text(
            "O programa soma os valores de cada parcela da conta.",
            72.0,
            714.0,
        ),
        text("Veja o exemplo:", 72.0, 700.0),
        text("let total = 0;", 72.0, 686.0).mono(),
    ];
    let prose = "O programa soma os valores de cada parcela da conta. Veja o exemplo:";
    assert_eq!(blocks_of_page(page), prose_then_code(prose));
}

#[test]
fn read_pdf_keeps_code_block_set_apart_from_prose() {
    // 14 pt between lines of prose, and 20 pt before the code.
    let page = vec![
        text(
            "O programa soma os valores de cada parcela da conta",
            72.0,
            714.0,
        ),
        text(
            "e guarda o total numa variável, como se vê no exemplo",
            72.0,
            700.0,
        ),
        text("let total = 0;", 72.0, 680.0).mono(),
    ];
    let prose = "O programa soma os valores de cada parcela da conta \
                 e guarda o total numa variável, como se vê no exemplo";
    assert_eq!(blocks_of_page(page), prose_then_code(prose));
}

/// Two full lines of prose that leave their sentence open, then `below`.
fn after_open_prose(below: Vec<Text>) -> Vec<Block> {
    let mut page = vec![
        text(
            "O programa soma os valores de cada parcela da conta",
            72.0,
            714.0,
        ),
        text(
            "e guarda o total numa variável, como se vê no exemplo",
            72.0,
            700.0,
        ),
    ];
    page.extend(below);
    blocks_of_page(page)
}

const OPEN_PROSE: &str = "O programa soma os valores de cada parcela da conta \
                          e guarda o total numa variável, como se vê no exemplo";

#[test]
fn read_pdf_keeps_listing_set_with_the_leading_of_prose_whole() {
    let listing = vec![
        text("let total = 0;", 72.0, 686.0).mono(),
        text("total += parcel;", 72.0, 672.0).mono(),
    ];
    let code = Block::Code {
        language: None,
        text: "let total = 0;\ntotal += parcel;".to_string(),
    };
    let blocks = [Block::Paragraph(vec![plain(OPEN_PROSE)]), code];
    assert_eq!(after_open_prose(listing), blocks);
}

#[test]
fn read_pdf_keeps_one_line_listing_after_a_colon() {
    let page = vec![
        text(
            "O programa soma os valores de cada parcela da conta",
            72.0,
            714.0,
        ),
        text(
            "e guarda o total numa variável, como se vê no exemplo:",
            72.0,
            700.0,
        ),
        text("let total = 0;", 72.0, 686.0).mono(),
    ];
    let prose = format!("{OPEN_PROSE}:");
    assert_eq!(blocks_of_page(page), prose_then_code(&prose));
}

#[test]
fn read_pdf_measures_full_line_from_the_margin_of_the_text() {
    // Far from the page edge, a short line still ends beyond 80% of its x.
    let page = vec![
        text(
            "O programa soma os valores de cada parcela da conta",
            300.0,
            714.0,
        ),
        text("como se vê no exemplo logo abaixo", 300.0, 700.0),
        text("let total = 0;", 300.0, 686.0).mono(),
    ];
    let prose =
        "O programa soma os valores de cada parcela da conta como se vê no exemplo logo abaixo";
    assert_eq!(blocks_of_page(page), prose_then_code(prose));
}

#[test]
fn read_pdf_keeps_code_indented_with_drawn_spaces_as_block() {
    let listing = vec![text("    let total = 0;", 72.0, 686.0).mono()];
    assert_eq!(after_open_prose(listing), prose_then_code(OPEN_PROSE));
}

#[test]
fn read_pdf_keeps_code_left_of_the_item_text_as_block() {
    // The text of the item starts at 79.5; the command, on the page margin.
    let page = vec![
        text(
            "• O programa soma os valores de cada parcela da conta",
            72.0,
            700.0,
        ),
        text("let total = 0;", 72.0, 686.0).mono(),
    ];
    let item = Block::Paragraph(vec![plain(
        "O programa soma os valores de cada parcela da conta",
    )]);
    let list = Block::List {
        ordered: false,
        items: vec![vec![item]],
    };
    let [_, code] = prose_then_code("");
    assert_eq!(blocks_of_page(page), [list, code]);
}

#[test]
fn read_pdf_keeps_size_of_line_that_starts_outside_the_code_font() {
    // No ASCII letter in the line but the number of its small note.
    let page = vec![
        text("O texto segue na linha de baixo com", 72.0, 700.0),
        text("é", 72.0, 686.0),
        text("1", 79.0, 686.0).size(8.0),
        text("e acaba na terceira.", 72.0, 672.0),
    ];
    let prose = "O texto segue na linha de baixo com é1 e acaba na terceira.";
    assert_eq!(blocks_of_page(page), [Block::Paragraph(vec![plain(prose)])]);
}

const AFTER_SPLIT_CODE: &str = "Depois o programa segue.";
const BEFORE_SPLIT_CODE: &str = "O programa soma os valores de cada parcela da conta \
     e guarda o total numa lista, como as que se criam com ";

#[test]
fn read_pdf_keeps_inline_code_split_at_its_dot_in_paragraph() {
    // The prose line ends in `Array.`, in the code font.
    let page = vec![
        text(
            "O programa soma os valores de cada parcela da conta",
            72.0,
            714.0,
        ),
        text(
            "e guarda o total numa lista, como as que se criam com",
            72.0,
            700.0,
        ),
        text("Array.", 368.0, 700.0).mono(),
        text("prototype.", 72.0, 686.0).mono(),
        text(AFTER_SPLIT_CODE, 72.0, 672.0),
    ];
    let [before, after] = [plain(BEFORE_SPLIT_CODE), plain(" Depois o programa segue.")];
    let content = vec![before, code("Array. prototype."), after];
    assert_eq!(blocks_of_page(page), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_item_whose_bullet_is_bigger_than_its_text_whole() {
    let page = vec![
        text("•", 72.0, 700.0).size(18.0),
        text("O programa soma os valores de cada", 86.0, 700.0),
        text("parcela da conta.", 86.0, 686.0),
    ];
    let item = Block::Paragraph(vec![plain(
        "O programa soma os valores de cada parcela da conta.",
    )]);
    let list = Block::List {
        ordered: false,
        items: vec![vec![item]],
    };
    assert_eq!(blocks_of_page(page), [list]);
}

#[test]
fn read_pdf_keeps_paragraph_with_note_number_after_leading_code() {
    let page = vec![
        text("Para ler o que foi digitado, chame", 72.0, 700.0),
        text("read_line()", 72.0, 686.0).mono(),
        text("1", 152.0, 686.0).size(8.0),
        text(" e guarde o texto.", 158.0, 686.0),
    ];
    let content = vec![
        plain("Para ler o que foi digitado, chame "),
        code("read_line()"),
        plain("1 e guarde o texto."),
    ];
    assert_eq!(blocks_of_page(page), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_code_left_of_an_indented_paragraph_as_block() {
    // An indented quote, and a command on the page margin below it.
    let page = vec![
        text(
            "O programa soma os valores de cada parcela da conta",
            100.0,
            714.0,
        ),
        text(
            "e guarda o total numa variável, como se vê no exemplo",
            100.0,
            700.0,
        ),
        text("let total = 0;", 72.0, 686.0).mono(),
    ];
    assert_eq!(blocks_of_page(page), prose_then_code(OPEN_PROSE));
}

#[test]
fn read_pdf_keeps_listing_whose_first_line_ends_in_a_bigger_callout() {
    let page = vec![
        text("O programa abaixo soma as parcelas.", 72.0, 710.0).size(10.0),
        text("fn main() { ", 72.0, 680.0).mono().size(9.0),
        text("¹", 136.8, 680.0),
        text("}", 72.0, 668.0).mono().size(9.0),
    ];
    let prose = plain("O programa abaixo soma as parcelas.");
    let listing = Block::Code {
        language: None,
        text: "fn main() { ¹\n}".to_string(),
    };
    let blocks = [Block::Paragraph(vec![prose]), listing];
    assert_eq!(blocks_of_page(page), blocks);
}

#[test]
fn read_pdf_keeps_paragraph_with_note_number_after_code_alone() {
    let page = vec![
        text("Para ler o que foi digitado, chame", 72.0, 700.0),
        text("read_line()", 72.0, 686.0).mono(),
        text("1", 152.0, 686.0).size(8.0),
        text(".", 156.5, 686.0),
        text("Depois o programa segue.", 72.0, 672.0),
    ];
    let before = plain("Para ler o que foi digitado, chame ");
    let after = plain("1. Depois o programa segue.");
    let content = vec![before, code("read_line()"), after];
    assert_eq!(blocks_of_page(page), [Block::Paragraph(content)]);
}

#[test]
fn read_pdf_keeps_footnote_whose_number_is_smaller_whole() {
    let page = vec![
        text("1", 72.0, 700.0).size(6.0),
        text(" O valor de cada parcela já vem com os juros", 75.5, 700.0).size(8.0),
        text("cobrados no mês.", 72.0, 690.0).size(8.0),
    ];
    let note = "1 O valor de cada parcela já vem com os juros cobrados no mês.";
    assert_eq!(blocks_of_page(page), [Block::Paragraph(vec![plain(note)])]);
}

#[test]
fn read_pdf_keeps_line_whose_only_letter_is_an_exponent_in_paragraph() {
    let page = vec![
        text("O custo da busca cresce com o nível (veja", 72.0, 700.0),
        text(") = 2", 72.0, 686.0),
        text("k", 96.4, 686.0).size(8.0),
        text(".", 100.4, 686.0),
        text("Depois o programa segue.", 72.0, 672.0),
    ];
    let prose = "O custo da busca cresce com o nível (veja ) = 2k. Depois o programa segue.";
    assert_eq!(blocks_of_page(page), [Block::Paragraph(vec![plain(prose)])]);
}
