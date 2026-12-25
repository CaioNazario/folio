//! What is a table, and one that can be rebuilt.

use super::tests::*;
use crate::model::{Block, Inline};
use crate::readers::pdf::figures::test_drawing::{PROSE, alts, book, drawn, prose, shown};
use crate::readers::pdf::test_pdf::{Text, Writer, text};

/// Adds to `writer` a font that reads its `a` as the character of `code`.
fn font_reading(writer: &mut Writer, code: &str) -> usize {
    let map = format!(
        "/CIDInit /ProcSet findresource begin 12 dict begin begincmap \
         1 begincodespacerange <00> <FF> endcodespacerange \
         1 beginbfchar <61> <{code}> endbfchar endcmap end end"
    );
    let map = writer.stream("", map.as_bytes());
    writer.add(format!(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /ToUnicode {map} 0 R >>"
    ))
}

/// A page of `parts`, then in a font that reads its `a` as the character of
/// `code` one glyph at each of `spots`, then `rest`.
fn page_with_glyph(
    parts: &[Vec<u8>],
    code: &str,
    spots: &[(u32, u32)],
    rest: &[Vec<u8>],
) -> Vec<u8> {
    let mut writer = Writer::default();
    let font = font_reading(&mut writer, code);
    let shows = |&(x, y): &(u32, u32)| format!("BT /F9 10 Tf {x} {y} Td (a) Tj ET ");
    let glyphs: String = spots.iter().map(shows).collect();
    let dict = format!(
        "/Type /XObject /Subtype /Form /BBox [0 0 612 792] \
         /Resources << /Font << /F9 {font} 0 R >> >>"
    );
    let form = writer.stream(&dict, glyphs.as_bytes());
    let content = [parts.concat(), b" /X1 Do ".to_vec(), rest.concat()].concat();
    let resources = format!("/XObject << /X1 {form} 0 R >>");
    writer.document(&[content], &resources, "<< >>");
    writer.finish()
}

#[test]
fn book_draws_a_table_with_a_glyph_it_cannot_read() {
    // A Wingdings mark, in the private use area, before an item.
    let parts = [shown(&[prose(700.0)]), drawn(GRID), shown(&cells())];
    let blocks = book(&page_with_glyph(&parts, "F077", &[(150, 560)], &[]));

    assert_eq!(sketch(&blocks), [PROSE, "image/png"]);
}

/// Rows of two cells, the second a title and a number, in boxes of two lines.
fn boxed_lines(seconds: [&str; 6]) -> Vec<Block> {
    let heights = [596.0, 582.0, 566.0, 552.0, 536.0, 522.0];
    let row = |(second, y): (&&str, &f64)| pair("Parte", second, *y);
    let texts: Vec<Text> = seconds.iter().zip(&heights).flat_map(row).collect();
    page(&rules(&[610, 575, 545, 515]), &texts)
}

#[test]
fn book_keeps_boxes_of_growing_page_numbers_as_text() {
    let blocks = boxed_lines([
        "Introducao 1",
        "Portao 3",
        "Muro 7",
        "Teto 9",
        "Piso 12",
        "Anexo 15",
    ]);

    assert_eq!(tables(&blocks), []);
}

#[test]
fn book_keeps_a_table_whose_cells_end_in_the_same_number() {
    let commands = ["rm file1", "cp file1", "mv file1", "ls file1"];
    let heights = [590.0, 560.0, 530.0, 500.0];
    let row = |(command, y): (&&str, &f64)| pair("Item", command, *y);
    let texts: Vec<Text> = commands.iter().zip(&heights).flat_map(row).collect();
    let blocks = page(&rules(&[610, 580, 550, 520, 490]), &texts);

    let rows = table(&[
        &["Item", "rm file1"],
        &["Item", "cp file1"],
        &["Item", "mv file1"],
        &["Item", "ls file1"],
    ]);
    assert_eq!(tables(&blocks), [rows]);
}

/// What the cell with two bullets reads as.
fn bulleted_note() -> Vec<Inline> {
    vec![
        Inline::Text("Falta:".to_string()),
        Inline::LineBreak,
        Inline::Bold(vec![Inline::Text("•".to_string())]),
        Inline::Text("tinta".to_string()),
        Inline::LineBreak,
        Inline::Text("● prego".to_string()),
    ]
}

#[test]
fn book_breaks_the_line_before_a_bullet_of_another_font_in_a_cell() {
    // A bold bullet set apart by a gap too narrow to read as a space, and
    // a round one in a font of its own.
    let texts = [
        pair("Item", "Nota", 590.0).to_vec(),
        pair("Portao", "Falta:", 560.0).to_vec(),
        vec![text("•", 250.0, 546.0).bold(), text("tinta", 255.4, 546.0)],
    ]
    .concat();
    let parts = [
        shown(&[prose(700.0)]),
        drawn(&tall_columns()),
        shown(&texts),
    ];
    let prego = shown(&[text("prego", 262.0, 532.0)]);
    let blocks = book(&page_with_glyph(&parts, "25CF", &[(250, 532)], &[prego]));

    let rows = vec![
        vec![words("Item"), words("Nota")],
        vec![words("Portao"), bulleted_note()],
    ];
    assert_eq!(tables(&blocks), [Block::Table { rows }]);
}

#[test]
fn book_joins_a_word_split_at_the_first_cell_of_a_header() {
    let texts = [
        pair("Opera-", "Estado", 594.0).to_vec(),
        vec![text("tor", 110.0, 584.0)],
        pair("Muro", "novo", 560.0).to_vec(),
        pair("Teto", "velho", 540.0).to_vec(),
        vec![text("O Operator assina.", 72.0, 300.0)],
    ]
    .concat();
    let blocks = page(&rules(&[610, 576, 520]), &texts);

    let rows = table(&[
        &["Operator", "Estado"],
        &["Muro", "novo"],
        &["Teto", "velho"],
    ]);
    assert_eq!(tables(&blocks), [rows]);
}

#[test]
fn book_draws_a_merged_header_with_its_table() {
    // A header of one box across both columns, and below it a cell that
    // spans two rows.
    let drawing = format!(
        "{}230 535 m 400 535 l S 230 520 m 230 580 l S 100 520 m 100 610 l S \
         400 520 m 400 610 l S",
        rules(&[610, 580, 550, 520])
    );
    let texts = [
        vec![text("Relatorio", 110.0, 590.0)],
        pair("Item", "Total", 560.0).to_vec(),
        pair("Muro", "450", 540.0).to_vec(),
        vec![text("900", 250.0, 524.0)],
    ]
    .concat();
    let blocks = page(&drawing, &texts);

    assert_eq!(sketch(&blocks), [PROSE, "image/png"]);
    assert_eq!(alts(&blocks), ["Relatorio\nItem Total\nMuro 450\n900"]);
}

/// A PDF of one page: a gray picture placed by `matrix`, and over it the
/// `content`.
pub fn page_with_picture(matrix: &str, content: &[u8]) -> Vec<u8> {
    let mut writer = Writer::default();
    let dict = "/Type /XObject /Subtype /Image /Width 2 /Height 2 \
                /ColorSpace /DeviceGray /BitsPerComponent 8";
    let image = writer.stream(dict, &[0, 85, 170, 255]);
    let picture = format!("q {matrix} cm /Im1 Do Q\n").into_bytes();
    let resources = format!("/XObject << /Im1 {image} 0 R >>");
    writer.document(&[[picture, content.to_vec()].concat()], &resources, "<< >>");
    writer.finish()
}

#[test]
fn book_keeps_text_boxed_over_a_picture_as_text() {
    let drawing = rules(&[610, 580, 550, 520]);
    let content = [shown(&[prose(700.0)]), drawn(&drawing), shown(&cells())].concat();
    let blocks = book(&page_with_picture("320 0 0 110 90 510", &content));

    assert_eq!(tables(&blocks), []);
    assert_eq!(alts(&blocks), [""]);
}
