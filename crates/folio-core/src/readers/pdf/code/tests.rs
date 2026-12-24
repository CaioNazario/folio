use super::code_block;
use crate::model::{Block, Inline};
use crate::readers::pdf::fonts::FontFace;
use crate::readers::pdf::glyphs::Glyph;
use crate::readers::pdf::lines::{Line, lines_of};
use crate::readers::pdf::read_pdf;
use crate::readers::pdf::test_pdf::{Text, pdf, text};

// The prose draws more glyphs than the code of any test below.
const BEFORE: &str = "A rotina a seguir soma os valores de cada parcela e guarda o total, \
    que o programa mostra na tela ao fim da conta.";
const AFTER: &str = "Depois disso o programa termina sem mostrar mais nada, e quem chamou \
    a rotina recebe o total que ela guardou.";

/// The advance of a 12 pt Courier glyph.
const COLUMN: f64 = 7.2;

fn code(line: &str, x: f64, y: f64) -> Text {
    text(line, x, y).mono()
}

/// The blocks of a page that shows `code` between two lines of prose.
fn blocks_around(code: Vec<Text>) -> Vec<Block> {
    let mut page = vec![text(BEFORE, 72.0, 700.0)];
    page.extend(code);
    page.push(text(AFTER, 72.0, 480.0));
    read_pdf(&pdf(&[page]), None).unwrap().blocks
}

fn para(text: &str) -> Block {
    Block::Paragraph(vec![Inline::Text(text.to_string())])
}

fn assert_code(lines: Vec<Text>, expected: &str) {
    let block = Block::Code {
        language: None,
        text: expected.to_string(),
    };
    assert_eq!(blocks_around(lines), [para(BEFORE), block, para(AFTER)]);
}

#[test]
fn read_pdf_turns_monospaced_lines_into_code_block() {
    let lines = vec![
        code("let total = a + b;", 72.0, 660.0),
        code("print(total);", 72.0, 646.0),
    ];
    assert_code(lines, "let total = a + b;\nprint(total);");
}

#[test]
fn read_pdf_keeps_indentation_of_code() {
    // No space glyph is drawn: only the position indents.
    let lines = vec![
        code("if ready {", 72.0 + 2.0 * COLUMN, 660.0),
        code("start();", 72.0 + 6.0 * COLUMN, 646.0),
        code("}", 72.0 + 2.0 * COLUMN, 632.0),
    ];
    assert_code(lines, "if ready {\n    start();\n}");
}

#[test]
fn read_pdf_keeps_column_alignment_inside_code_line() {
    // The gaps have no space glyph.
    let lines = vec![
        code("id", 72.0, 660.0),
        code("= 1;", 72.0 + 8.0 * COLUMN, 660.0),
        code("name", 72.0, 646.0),
        code("= 2;", 72.0 + 8.0 * COLUMN, 646.0),
    ];
    assert_code(lines, "id      = 1;\nname    = 2;");
}

#[test]
fn read_pdf_keeps_blank_lines_of_code() {
    // 12 pt between lines, so 36 pt leave two empty ones.
    let lines = vec![
        code("use std::fs;", 72.0, 660.0),
        code("fn main() {", 72.0, 624.0),
        code("run();", 72.0 + 4.0 * COLUMN, 612.0),
        code("}", 72.0, 600.0),
        code("fn run() {}", 72.0, 576.0),
    ];
    assert_code(
        lines,
        "use std::fs;\n\n\nfn main() {\n    run();\n}\n\nfn run() {}",
    );
}

#[test]
fn read_pdf_ignores_line_of_spaces_between_code_lines() {
    // The line of spaces starts left of the code and adds no empty line
    // of its own: the gap already counts one.
    let lines = vec![
        code("let a = 1;", 72.0, 660.0),
        code("let b = 2;", 72.0, 646.0),
        code("    ", 72.0 - 2.0 * COLUMN, 632.0),
        code("print(a + b);", 72.0, 618.0),
    ];
    assert_code(lines, "let a = 1;\nlet b = 2;\n\nprint(a + b);");
}

#[test]
fn read_pdf_keeps_code_line_ending_in_hyphen_apart() {
    let lines = vec![
        code("git log --pretty -", 72.0, 660.0),
        code("cat notes.txt", 72.0, 646.0),
    ];
    assert_code(lines, "git log --pretty -\ncat notes.txt");
}

#[test]
fn read_pdf_writes_drawn_soft_hyphen_of_code_as_hyphen() {
    let lines = vec![code("ls \u{ad}la", 72.0, 660.0), code("pwd", 72.0, 646.0)];
    assert_code(lines, "ls -la\npwd");
}

#[test]
fn read_pdf_accepts_non_ascii_glyph_of_other_font_in_code() {
    // The ellipsis of Helvetica is 12 pt wide, not one column.
    let lines = vec![
        code("print(\"", 72.0, 660.0),
        text("…", 72.0 + 7.0 * COLUMN, 660.0),
        code("\");", 72.0 + 7.0 * COLUMN + 12.0, 660.0),
        code("exit();", 72.0, 646.0),
    ];
    assert_code(lines, "print(\"…\");\nexit();");
}

#[test]
fn read_pdf_writes_one_space_for_code_glyph_far_off_the_page() {
    let lines = vec![
        code("let total", 72.0, 660.0),
        code("end", 1_000_000.0, 660.0),
        code("print(total);", 72.0, 646.0),
    ];
    assert_code(lines, "let total end\nprint(total);");
}

/// The glyphs of `text` in a 10 pt monospaced font, 6 pt apart.
fn drawn(text: &str, x: f64, y: f64) -> Vec<Glyph> {
    let glyph = |(i, character): (usize, char)| {
        let x = x + 6.0 * i as f64;
        Glyph {
            text: character.to_string(),
            x,
            y,
            end: x + 6.0,
            size: 10.0,
            em: 10.0,
            face: FontFace::default(),
            font: Some(1),
            advance: Some(600.0),
            mono: true,
            invisible: false,
        }
    };
    text.chars().enumerate().map(glyph).collect()
}

/// The text of the code block of `glyphs`, one line per baseline.
fn text_of_block(lines: Vec<Vec<Glyph>>) -> String {
    let lines: Vec<Line> = lines.into_iter().flat_map(lines_of).collect();
    let Block::Code { text, .. } = code_block(&lines) else {
        panic!("not a code block");
    };
    text
}

#[test]
fn code_block_keeps_leading_above_half_the_font_size() {
    // A baseline may move inside a line, so two lines can be very close.
    let lines = vec![
        drawn("one", 72.0, 100.0),
        drawn("two", 72.0, 103.0),
        drawn("end", 72.0, 133.0),
    ];
    assert_eq!(text_of_block(lines), "one\ntwo\n\n\n\n\n\nend");
}

#[test]
fn read_pdf_never_joins_two_lines_of_code() {
    // The first gap is far below the 30 pt of the others.
    let lines = vec![
        code("first();", 72.0, 660.0),
        code("second();", 72.0, 653.0),
        code("third();", 72.0, 623.0),
        code("fourth();", 72.0, 593.0),
        code("fifth();", 72.0, 563.0),
    ];
    assert_code(lines, "first();\nsecond();\nthird();\nfourth();\nfifth();");
}

#[test]
fn code_block_gives_double_width_glyph_two_columns() {
    // Each ideograph is 1000 units wide, the other glyphs 600.
    let mut line = drawn("p(\"", 72.0, 100.0);
    for (i, mut ideograph) in drawn("世界", 90.0, 100.0).into_iter().enumerate() {
        ideograph.x = 90.0 + 12.0 * i as f64;
        ideograph.advance = Some(1000.0);
        ideograph.end = ideograph.x + 10.0;
        line.push(ideograph);
    }
    line.extend(drawn("\")", 114.0, 100.0));
    assert_eq!(text_of_block(vec![line]), "p(\"世界\")");
}

#[test]
fn read_pdf_measures_code_line_by_its_first_visible_glyph() {
    // The line starts with a space of a much smaller size.
    let lines = vec![
        code("if ready {", 72.0, 660.0),
        code(" ", 72.0, 646.0).size(2.0),
        code("start();", 72.0 + 4.0 * COLUMN, 646.0),
    ];
    assert_code(lines, "if ready {\n    start();");
}

/// A 10 pt glyph at (`x`, 100) that takes `width` points of the page.
fn placed(character: char, x: f64, width: f64) -> Glyph {
    let mut glyph = drawn(&character.to_string(), x, 100.0).remove(0);
    glyph.end = x + width;
    glyph
}

/// `text` in a proportional font, `width` points a glyph.
fn proportional(text: &str, x: f64, width: f64) -> Vec<Glyph> {
    let glyph = |(i, character): (usize, char)| {
        let mut glyph = placed(character, x + width * i as f64, width);
        glyph.mono = false;
        glyph
    };
    text.chars().enumerate().map(glyph).collect()
}

#[test]
fn code_block_keeps_narrow_space_drawn_in_another_font() {
    // The space of Helvetica is less than half a column wide.
    let mut line = drawn("//", 72.0, 100.0);
    line.extend(proportional("да", 84.0, 5.0));
    line.extend(proportional(" ", 94.0, 2.8));
    line.extend(proportional("нет", 96.8, 5.0));
    assert_eq!(text_of_block(vec![line]), "//да нет");
}

#[test]
fn code_block_measures_columns_by_its_ascii_glyphs() {
    // Columns of 4.5 pt; each ideograph takes two, and there are more.
    let ascii = "abcd".chars().enumerate();
    let first = ascii.map(|(i, c)| placed(c, 72.0 + 4.5 * i as f64, 4.5));
    let ideographs = "一二三四五六".chars().enumerate();
    let mut second: Vec<Glyph> = ideographs
        .map(|(i, c)| placed(c, 90.0 + 9.0 * i as f64, 9.0))
        .collect();
    second.iter_mut().for_each(|glyph| glyph.y = 112.0);
    let lines = vec![first.collect(), second];
    assert_eq!(text_of_block(lines), "abcd\n    一二三四五六");
}

#[test]
fn code_block_of_squeezed_font_keeps_indentation() {
    // The book narrows the font: 600 units of 8.94 pt take only 4.8 pt.
    let squeezed = |character, x, y| {
        let mut glyph = placed(character, x, 4.8);
        (glyph.y, glyph.size) = (y, 8.94);
        glyph
    };
    let lines = vec![
        vec![squeezed('{', 72.0, 100.0)],
        vec![squeezed('x', 72.0 + 8.0 * 4.8, 110.0)],
    ];
    assert_eq!(text_of_block(lines), "{\n        x");
}

#[test]
fn code_block_skips_undeclared_width_when_measuring_columns() {
    // A font without widths reports 0 for the arrow.
    let mut arrow = drawn("→ab", 72.0, 100.0);
    (arrow[0].advance, arrow[0].end) = (Some(0.0), 72.0);
    (arrow[1].x, arrow[1].end) = (72.0, 78.0);
    (arrow[2].x, arrow[2].end) = (78.0, 84.0);
    let mut unknown = drawn("ab", 72.0, 100.0);
    unknown.iter_mut().for_each(|glyph| glyph.advance = None);
    let texts = [arrow, unknown].map(|line| text_of_block(vec![line]));
    assert_eq!(texts, ["→ab", "ab"]);
}

#[test]
fn code_block_limits_the_spaces_of_one_line() {
    // Each gap is 299 columns wide: only the first fits in the line.
    let line = (0..4).flat_map(|i| drawn("a", 72.0 + 1800.0 * f64::from(i), 100.0));
    let expected = format!("a{}a a a", " ".repeat(299));
    assert_eq!(text_of_block(vec![line.collect()]), expected);
}

#[test]
fn code_block_keeps_words_together_past_the_space_limit() {
    // A gap of 499 columns, then two of 2 that pass the limit, then a word.
    let mut line = drawn("a", 72.0, 100.0);
    for x in [3072.0, 3090.0, 3108.0] {
        line.extend(drawn("a", x, 100.0));
    }
    line.extend(drawn("return", 3120.0, 100.0));
    let expected = format!("a{}a a a return", " ".repeat(499));
    assert_eq!(text_of_block(vec![line]), expected);
}

#[test]
fn code_block_measures_columns_of_narrow_font_without_drawn_spaces() {
    // A font of 450 units at 10 pt: a step over a space is 9 pt, below the
    // size of the font.
    let narrow = |character, column: u8, y| {
        let mut glyph = placed(character, 72.0 + 4.5 * f64::from(column), 4.5);
        (glyph.y, glyph.advance) = (y, Some(450.0));
        glyph
    };
    let first = [('a', 0), ('=', 2), ('b', 4), ('+', 6), ('c', 8)];
    let second = [('d', 4), ('=', 6), ('e', 8)];
    let lines = vec![
        first.map(|(c, column)| narrow(c, column, 100.0)).to_vec(),
        second.map(|(c, column)| narrow(c, column, 112.0)).to_vec(),
    ];
    assert_eq!(text_of_block(lines), "a = b + c\n    d = e");
}

#[test]
fn code_block_gives_no_column_to_combining_mark() {
    // The accent is drawn over the `e`, and the space after it is not drawn.
    let mut line = drawn("e", 72.0, 100.0);
    let mut accent = placed('\u{301}', 78.0, 0.0);
    accent.advance = Some(0.0);
    line.push(accent);
    line.extend(drawn("b", 84.0, 100.0));
    assert_eq!(text_of_block(vec![line]), "e\u{301} b");
}

#[test]
fn code_block_counts_the_gap_before_a_combining_mark_once() {
    // The space before the accent is not drawn.
    let mut line = drawn("'", 72.0, 100.0);
    let mut accent = placed('\u{301}', 84.0, 0.0);
    accent.advance = Some(0.0);
    line.push(accent);
    line.extend(drawn("'", 84.0, 100.0));
    assert_eq!(text_of_block(vec![line]), "' \u{301}'");
}

#[test]
fn code_block_keeps_words_with_full_width_combining_mark_together() {
    // The accent takes a whole column of the font.
    let mut line = drawn("cafe", 72.0, 100.0);
    line.push(placed('\u{301}', 96.0, 6.0));
    line.extend(drawn(".txt", 102.0, 100.0));
    assert_eq!(text_of_block(vec![line]), "cafe\u{301}.txt");
}

#[test]
fn code_block_keeps_space_after_combining_mark_of_unknown_width() {
    // The space after the accent is not drawn, and the reader makes up where
    // the accent ends: 500 units without a width, 1000 by default in a Type0.
    let texts = [(None, 5.0), (Some(1000.0), 10.0)].map(|(advance, made_up)| {
        let mut line = drawn("e", 72.0, 100.0);
        let mut accent = placed('\u{301}', 78.0, made_up);
        accent.advance = advance;
        line.push(accent);
        line.extend(drawn("b", 84.0, 100.0));
        text_of_block(vec![line])
    });
    assert_eq!(texts, ["e\u{301} b", "e\u{301} b"]);
}

#[test]
fn read_pdf_does_not_take_index_entry_as_code() {
    let entry = vec![
        code("ReadLine", 72.0, 660.0),
        text("27", 72.0 + 9.0 * COLUMN, 660.0),
    ];
    let index = Block::Paragraph(vec![
        Inline::Code("ReadLine".to_string()),
        Inline::Text(" 27".to_string()),
    ]);
    assert_eq!(blocks_around(entry), [para(BEFORE), index, para(AFTER)]);
}

#[test]
fn read_pdf_keeps_monospaced_heading_as_heading() {
    let title = vec![code("Instalar a biblioteca", 72.0, 660.0).size(20.0)];
    let heading = Block::Heading {
        level: 1,
        content: vec![Inline::Text("Instalar a biblioteca".to_string())],
    };
    assert_eq!(blocks_around(title), [para(BEFORE), heading, para(AFTER)]);
}

#[test]
fn read_pdf_does_not_take_code_line_as_list_item() {
    let lines = vec![
        code("nomes aceitos:", 72.0, 660.0),
        code("- nome", 72.0, 646.0),
        code("1. passo", 72.0, 632.0),
    ];
    assert_code(lines, "nomes aceitos:\n- nome\n1. passo");
}

#[test]
fn read_pdf_of_wholly_monospaced_document_has_no_code() {
    // A typewritten contract: only its short footer is in another font.
    let page = vec![
        code("Contrato de aluguel entre as partes,", 72.0, 660.0),
        code("que assinam as duas vias deste termo.", 72.0, 646.0),
        text("Anexo A", 72.0, 400.0),
    ];
    let blocks = read_pdf(&pdf(&[page]), None).unwrap().blocks;
    let body = "Contrato de aluguel entre as partes, que assinam as duas vias deste termo.";
    assert_eq!(blocks, [para(body), para("Anexo A")]);
}

#[test]
fn read_pdf_ignores_invisible_text_when_looking_for_code() {
    // The text layer of a scan: invisible, in one monospaced font.
    let layer = vec![
        code("Texto reconhecido na", 72.0, 660.0).rendered(3),
        code("imagem digitalizada.", 72.0, 646.0).rendered(3),
    ];
    let body = "Texto reconhecido na imagem digitalizada.";
    assert_eq!(
        blocks_around(layer),
        [para(BEFORE), para(body), para(AFTER)]
    );
}

#[test]
fn read_pdf_keeps_invisible_line_between_code_lines() {
    let lines = vec![
        code("open(a, b);", 72.0, 660.0),
        text("nota oculta", 72.0, 646.0).rendered(3),
        code("close(a, b);", 72.0, 632.0),
    ];
    let block = |text: &str| Block::Code {
        language: None,
        text: text.to_string(),
    };
    let expected = [
        para(BEFORE),
        block("open(a, b);"),
        para("nota oculta"),
        block("close(a, b);"),
        para(AFTER),
    ];
    assert_eq!(blocks_around(lines), expected);
}

/// The blocks of 9 pt prose around `line`, which follows a space of `space` pt.
fn blocks_after_space(space: f64, line: Text) -> Vec<Block> {
    let page = vec![
        text(BEFORE, 72.0, 700.0).size(9.0),
        text(" ", 72.0, 660.0).size(space),
        line,
        text(AFTER, 72.0, 480.0).size(9.0),
    ];
    read_pdf(&pdf(&[page]), None).unwrap().blocks
}

#[test]
fn read_pdf_measures_heading_by_its_first_visible_glyph() {
    // Code after a larger space is no heading.
    let small = blocks_after_space(12.0, code("let total = 1;", 90.0, 660.0).size(9.0));
    let block = Block::Code {
        language: None,
        text: "let total = 1;".to_string(),
    };
    assert_eq!(small, [para(BEFORE), block, para(AFTER)]);
    // A title after a smaller space is still a heading.
    let large = blocks_after_space(2.0, code("Instalar", 90.0, 660.0).size(20.0));
    let heading = Block::Heading {
        level: 1,
        content: vec![Inline::Text(" Instalar".to_string())],
    };
    assert_eq!(large, [para(BEFORE), heading, para(AFTER)]);
}
