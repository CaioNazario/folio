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
