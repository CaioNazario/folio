//! Tests of the displayed formulas of a book.

use crate::model::Block;
use crate::readers::pdf::figures::test_drawing::{
    CAPTION, alts, book, bytes_of, drawn, only_png, outline, page_of, prose, read, roof, shown,
};
use crate::readers::pdf::test_pdf::{Text, Writer, text};

/// A PDF of one page with prose above and below `parts`.
fn between_prose(parts: &[Vec<u8>]) -> Vec<u8> {
    let above = shown(&[prose(700.0), prose(686.0)]);
    let below = shown(&[prose(560.0), prose(546.0)]);
    page_of(&[above, parts.concat(), below])
}

const AROUND: [&str; 2] = [
    "Aos dez dias do mes de marco reuniu-se a assembleia geral. Aos dez dias do mes de marco reuniu-se a assembleia geral.",
    "image/png",
];

/// `E = mc²` on a line of its own, at the height `y`.
fn energy(y: f64) -> [Text; 2] {
    let raised = text("2", 288.0, y + 5.0).size(8.0);
    [text("E = mc", 250.0, y), raised]
}

/// The pixels per unit and the unit of the `pHYs` of the only image.
fn density(blocks: &[Block]) -> Option<(u32, png::Unit)> {
    let bytes = blocks.iter().find_map(bytes_of).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let reader = decoder.read_info().unwrap();
    let dims = reader.info().pixel_dims?;
    Some((dims.xppu, dims.unit))
}

/// The width in pixels of the only image of `blocks`.
fn width_of(blocks: &[Block]) -> u32 {
    only_png(blocks).0
}

#[test]
fn book_keeps_a_displayed_formula_as_an_image() {
    let blocks = book(&between_prose(&[shown(&energy(630.0))]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
    // 200 dpi for a body of 12 points, in pixels per meter.
    assert_eq!(density(&blocks), Some((7874, png::Unit::Meter)));
}

#[test]
fn book_keeps_a_formula_with_a_fraction_as_an_image() {
    let terms = shown(&[text("a + b", 250.0, 634.0), text("c + d", 250.0, 623.0)]);
    // The bar of the fraction goes past its terms.
    let bar = drawn("230 630 m 330 630 l S");

    let blocks = book(&between_prose(&[terms, bar]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
    // 100 points of bar at 200 dpi, at least.
    assert!(width_of(&blocks) > 277, "{}", width_of(&blocks));
}

#[test]
fn book_keeps_the_number_of_a_formula_in_its_image() {
    let number = shown(&[text("(2.45)", 360.0, 630.0)]);

    let blocks = book(&between_prose(&[shown(&energy(630.0)), number]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
    assert!(alts(&blocks)[0].ends_with("(2.45)"), "{:?}", alts(&blocks));
}

#[test]
fn book_writes_the_text_of_a_formula_in_one_line() {
    let blocks = book(&between_prose(&[shown(&energy(630.0))]));

    assert_eq!(alts(&blocks), ["E = mc2"]);
}

#[test]
fn book_joins_the_rows_of_an_aligned_formula() {
    let rows = shown(&[energy(630.0), energy(614.0)].concat());

    let blocks = book(&between_prose(&[rows]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
    assert_eq!(alts(&blocks), ["E = mc2 E = mc2"]);
}

#[test]
fn book_keeps_a_formula_in_a_sentence_as_text() {
    let sentence = shown(&[
        text("Seja E = mc", 72.0, 630.0),
        text("2", 140.0, 635.0).size(8.0),
        text("a energia do corpo parado.", 150.0, 630.0),
    ]);

    let blocks = book(&between_prose(&[sentence]));

    assert!(alts(&blocks).is_empty(), "{:?}", outline(&blocks));
}

#[test]
fn book_keeps_the_last_line_of_a_paragraph_with_an_exponent_as_text() {
    let last = shown(&[
        text("area = x", 72.0, 672.0),
        text("2", 118.0, 677.0).size(8.0),
    ]);

    let blocks = book(&between_prose(&[last]));

    assert!(alts(&blocks).is_empty(), "{:?}", outline(&blocks));
}

#[test]
fn book_keeps_code_with_operators_as_code() {
    let code = shown(&[
        text("total = count + 1;", 90.0, 630.0).mono(),
        text("index = index + 2;", 90.0, 619.0).mono(),
    ]);

    let blocks = book(&between_prose(&[code]));

    assert!(alts(&blocks).is_empty(), "{:?}", outline(&blocks));
}

#[test]
fn book_keeps_a_list_of_short_expressions_as_text() {
    let items = shown(&[
        text("a) x = y + 1", 90.0, 630.0),
        text("b) y = x + 2", 90.0, 619.0),
    ]);

    let blocks = book(&between_prose(&[items]));

    assert!(alts(&blocks).is_empty(), "{:?}", outline(&blocks));
}

#[test]
fn book_keeps_prose_around_a_tall_bracket_as_text() {
    // The line of prose runs through what is beside it.
    let parts = shown(&[
        text("1 + 0", 340.0, 641.0),
        text("0 + 1", 340.0, 630.0),
        text("onde a matriz", 72.0, 626.0),
    ]);

    let blocks = book(&between_prose(&[parts]));

    assert!(alts(&blocks).is_empty(), "{:?}", outline(&blocks));
}

#[test]
fn book_keeps_an_equation_without_anything_stacked_as_text() {
    let equation = shown(&[text("a + b = c + d", 250.0, 630.0)]);

    let blocks = book(&between_prose(&[equation]));

    assert!(alts(&blocks).is_empty(), "{:?}", outline(&blocks));
}

#[test]
fn read_pdf_still_reads_a_formula_as_text() {
    let blocks = read(&between_prose(&[shown(&energy(630.0))]));

    assert!(alts(&blocks).is_empty());
    assert!(outline(&blocks).iter().any(|line| line.contains("E = mc")));
}

/// The letters of `blocks`, those of the images too, in any order.
fn letters(blocks: &[Block]) -> Vec<char> {
    let said = [outline(blocks), alts(blocks)].concat();
    let text = said.iter().filter(|line| *line != "image/png");
    let shown = text.flat_map(|line| line.chars());
    let mut letters: Vec<char> = shown.filter(|c| !c.is_whitespace()).collect();
    letters.sort_unstable();
    letters
}

#[test]
fn book_says_every_letter_the_image_of_a_formula_takes() {
    let parts = shown(&[energy(630.0).as_slice(), &[text("total", 260.0, 610.0)]].concat());
    // The stroke takes the region of the formula down over the word.
    let stroke = drawn("294 636 m 294 605 l S");
    let pdf = between_prose(&[parts, stroke]);

    let blocks = book(&pdf);

    assert_eq!(letters(&blocks), letters(&read(&pdf)));
}

#[test]
fn book_keeps_the_letters_at_the_edge_of_a_formula_whole() {
    // The formula ends a third into the letter, short of its middle.
    let parts = shown(&[energy(630.0).as_slice(), &[text("m", 289.0, 610.0)]].concat());
    let stroke = drawn("260 636 m 260 605 l S");

    let blocks = book(&between_prose(&[parts, stroke]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
    assert_eq!(alts(&blocks), ["E = mc2 m"]);
}

#[test]
fn book_draws_formulas_that_overlap_as_one() {
    let parts = shown(&[energy(640.0), energy(610.0)].concat());
    // The stroke takes the region of the first down into the second.
    let stroke = drawn("294 646 m 294 612 l S");

    let blocks = book(&between_prose(&[parts, stroke]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
}

#[test]
fn book_keeps_a_formula_out_of_the_figure_beside_it() {
    // The lines of the formula go around the corner of the figure, so their
    // region takes part of it, label included.
    let formula = shown(&[
        text("x = y + z", 150.0, 614.0),
        text("n", 230.0, 599.0),
        text("i", 237.0, 592.0).size(8.0),
    ]);
    let pdf = page_of(&[
        shown(&[prose(700.0), prose(686.0)]),
        roof(),
        shown(&[text("Top", 145.0, 590.0), text(CAPTION, 72.0, 470.0)]),
        formula,
    ]);

    let blocks = book(&pdf);

    let labels = letters(&blocks).iter().filter(|&&c| c == 'T').count();
    assert_eq!(labels, 1, "{:?}", alts(&blocks));
}

#[test]
fn book_keeps_the_denominators_of_a_formula_in_its_image() {
    // du/dx + dv/dx: the terms of the fractions are words with no sign.
    let terms = shown(&[
        text("du", 250.0, 634.0),
        text("dv", 278.0, 634.0),
        text("+", 266.0, 630.0),
        text("dx", 250.0, 620.0),
        text("dx", 278.0, 620.0),
    ]);
    let bars = drawn("248 631 m 264 631 l S 276 631 m 292 631 l S");

    let blocks = book(&between_prose(&[terms, bars]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
    assert_eq!(alts(&blocks), ["du dv + dx dx"]);
}

#[test]
fn book_keeps_a_line_over_a_rule_at_the_margin_as_text() {
    // An underlined title right over a formula.
    let parts = shown(&[energy(630.0).as_slice(), &[text("Resumo", 72.0, 646.0)]].concat());
    let rule = drawn("72 643 m 120 643 l S");

    let blocks = book(&between_prose(&[parts, rule]));

    assert!(
        outline(&blocks).contains(&"Resumo".to_string()),
        "{:?}",
        alts(&blocks)
    );
}

/// Two phrases in angle brackets, at the lines of [`code_with_angle_brackets`],
/// as a form in the Symbol font, which no other test font has.
fn angle_brackets(writer: &mut Writer) -> usize {
    let symbol = writer.add("<< /Type /Font /Subtype /Type1 /BaseFont /Symbol >>");
    let fonts = format!("<< /Font << /S1 {symbol} 0 R >> >>");
    let dict = format!("/Type /XObject /Subtype /Form /BBox [0 0 612 792] /Resources {fonts}");
    let marks =
        "BT /S1 12 Tf 170 630 Td <E1> Tj 40 0 Td <F1> Tj -40 -11 Td <E1> Tj 40 0 Td <F1> Tj ET";
    writer.stream(&dict, marks.as_bytes())
}

/// A PDF of one page of prose around two lines of code, each with a phrase in
/// angle brackets.
fn code_with_angle_brackets() -> Vec<u8> {
    let mut writer = Writer::default();
    let resources = format!("/XObject << /Fm1 {} 0 R >>", angle_brackets(&mut writer));
    let line = |y| {
        let open = text("(define f", 90.0, y).mono();
        [open, text("body", 178.0, y).mono()]
    };
    let above = shown(&[prose(700.0), prose(686.0)]);
    let code = shown(&[630.0, 619.0].map(line).concat());
    let below = shown(&[prose(560.0), prose(546.0)]);
    let parts = [above, code, drawn("/Fm1 Do"), below];
    writer.document(&[parts.concat()], &resources, "<< >>");
    writer.finish()
}

#[test]
fn book_keeps_code_with_angle_brackets_as_text() {
    let blocks = book(&code_with_angle_brackets());

    assert!(
        letters(&blocks).contains(&'\u{2329}'),
        "{:?}",
        outline(&blocks)
    );
    assert!(alts(&blocks).is_empty(), "{:?}", outline(&blocks));
}

#[test]
fn book_keeps_the_number_of_a_formula_set_under_it_in_its_image() {
    // Alone on its line, "(2)" is the number of the formula, not an item.
    let number = shown(&[text("(2)", 360.0, 624.0)]);

    let blocks = book(&between_prose(&[shown(&energy(630.0)), number]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
    assert_eq!(alts(&blocks), ["E = mc2 (2)"]);
}

#[test]
fn book_measures_the_gap_of_a_formula_from_all_its_lines() {
    // The second line, a mark far to the right, ends higher than the first:
    // the third is close to the formula, not to that mark.
    let parts = shown(&[
        text("E = mc", 250.0, 630.0),
        text("i", 288.0, 623.0).size(8.0),
        text("j", 380.0, 626.0).size(8.0),
        text("y = x + 1", 250.0, 606.0),
    ]);

    let blocks = book(&between_prose(&[parts]));

    assert_eq!(outline(&blocks), [AROUND[0], AROUND[1], AROUND[0]]);
    assert!(
        alts(&blocks)[0].contains("y = x + 1"),
        "{:?}",
        alts(&blocks)
    );
}
