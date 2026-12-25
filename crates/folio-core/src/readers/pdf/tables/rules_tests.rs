//! One rule of how a table is found and rebuilt per test.

use super::tests::*;
use super::verdict_tests::page_with_picture;
use crate::model::Block;
use crate::readers::pdf::figures::test_drawing::{
    CAPTION, PROSE, book, drawn, page_of, prose, shown,
};
use crate::readers::pdf::test_pdf::{Text, text};

#[test]
fn book_draws_a_table_with_a_divider_over_part_of_its_height() {
    let drawing = format!("{} 330 550 m 330 610 l S", columns_only());
    let texts = [pair("Item", "Total", 590.0), pair("Muro", "450", 560.0)].concat();

    assert_eq!(sketch(&page(&drawing, &texts)), [PROSE, "image/png"]);
}

#[test]
fn book_draws_a_table_with_a_picture_in_a_cell() {
    let content = [shown(&[prose(700.0)]), drawn(GRID), shown(&cells())].concat();
    let blocks = book(&page_with_picture("30 0 0 20 225 555", &content));

    assert_eq!(sketch(&blocks), [PROSE, "image/png"]);
}

#[test]
fn book_leaves_a_table_to_the_figure_that_covers_it() {
    // A drawing above the grid and the caption below it.
    let pdf = page_of(&[
        shown(&[prose(700.0)]),
        drawn("100 630 m 150 660 l 200 630 l S"),
        drawn(GRID),
        shown(&cells()),
        shown(&[text(CAPTION, 72.0, 490.0)]),
    ]);

    assert_eq!(sketch(&book(&pdf)), [PROSE, "image/png", CAPTION]);
}

#[test]
fn book_keeps_the_larger_of_two_tables_that_overlap() {
    // A narrower ruled table inside the right column of a wider one.
    let drawing = format!(
        "{}230 500 m 230 610 l S 240 570 m 390 570 l S 240 540 m 390 540 l S \
         240 510 m 390 510 l S",
        rules(&[610, 580, 500])
    );
    let texts = [
        pair("Item", "Total", 590.0).to_vec(),
        vec![
            text("Muro", 110.0, 550.0),
            text("a", 250.0, 550.0),
            text("b", 340.0, 550.0),
            text("c", 250.0, 520.0),
            text("d", 340.0, 520.0),
        ],
    ]
    .concat();

    assert_eq!(sketch(&page(&drawing, &texts)), [PROSE, "table"]);
}

#[test]
fn book_keeps_an_exponent_in_the_line_of_its_cell() {
    let texts = [
        pair("Sala", "Area", 590.0).to_vec(),
        pair("Um", "40 m", 560.0).to_vec(),
        vec![text("2", 281.0, 567.0).size(7.0)],
        pair("Dois", "9", 535.0).to_vec(),
    ]
    .concat();
    let blocks = page(&rules(&[610, 580, 520]), &texts);

    let rows = table(&[&["Sala", "Area"], &["Um", "40 m 2"], &["Dois", "9"]]);
    assert_eq!(tables(&blocks), [rows]);
}

#[test]
fn book_splits_the_two_lines_under_a_header() {
    let texts = [
        pair("Item", "Total", 590.0),
        pair("Muro", "450", 560.0),
        pair("Teto", "300", 546.0),
    ]
    .concat();

    let rows = table(&[&["Item", "Total"], &["Muro", "450"], &["Teto", "300"]]);
    assert_eq!(tables(&page(&columns_only(), &texts)), [rows]);
}

#[test]
fn book_draws_a_table_with_a_first_cell_alone_on_its_line() {
    let texts: Vec<Text> = [
        pair("Item", "Total", 590.0).to_vec(),
        pair("Muro", "450", 560.0).to_vec(),
        vec![text("Extra", 110.0, 535.0)],
    ]
    .concat();
    let blocks = page(&rules(&[610, 580, 520]), &texts);

    assert_eq!(sketch(&blocks), [PROSE, "image/png"]);
}

#[test]
fn book_shows_a_soft_hyphen_drawn_in_a_cell() {
    let mut texts = cells();
    texts[2] = text("bem\u{ad}vindo", 110.0, 560.0);
    let rows = table(&[&["Item", "Total"], &["bem-vindo", "900"], &["Muro", "450"]]);
    let found: Vec<Block> = tables(&page(GRID, &texts));

    assert_eq!(found, [rows]);
}

/// Ten rows of two cells, 50 points high each, from 680 down to 180.
fn tall_cells() -> Vec<Text> {
    let row = |at: u32| pair("Muro", "450", 660.0 - f64::from(at) * 50.0);
    (0..10).flat_map(row).collect()
}

#[test]
fn book_keeps_a_caption_above_a_box_out_of_the_table() {
    let heights = [680, 630, 580, 530, 480, 430, 380, 330, 280, 230, 180];
    let drawing = format!(
        "{}230 180 m 230 680 l S 100 100 300 55 re S",
        rules(&heights)
    );
    let caption = "Tabela 8.1 Comparando valores de texto.";
    let mut texts = tall_cells();
    texts.push(text(caption, 150.0, 163.0));
    texts.push(text("Concepts", 110.0, 125.0));
    let blocks = book(&page_of(&[
        shown(&[prose(720.0)]),
        drawn(&drawing),
        shown(&texts),
    ]));

    let rows: [&[&str]; 10] = [&["Muro", "450"]; 10];
    assert_eq!(tables(&blocks), [table(&rows)]);
    assert_eq!(sketch(&blocks), [PROSE, "table", caption, "Concepts"]);
}

#[test]
fn book_keeps_a_row_without_dividers_inside_a_table() {
    let heights = [680, 630, 580, 530, 480, 430, 405, 355, 305, 255, 205];
    let drawing = format!(
        "{}230 430 m 230 680 l S 230 205 m 230 405 l S",
        rules(&heights)
    );
    let row = |y: f64| pair("Muro", "450", y);
    let above = [660.0, 610.0, 560.0, 510.0, 460.0];
    let below = [385.0, 335.0, 285.0, 235.0];
    let mut texts: Vec<Text> = above.into_iter().flat_map(row).collect();
    texts.push(text("Trig", 110.0, 413.0));
    texts.extend(below.into_iter().flat_map(row));
    let blocks = book(&page_of(&[
        shown(&[prose(720.0)]),
        drawn(&drawing),
        shown(&texts),
    ]));

    let mut rows: Vec<&[&str]> = vec![&["Muro", "450"]; 5];
    rows.push(&["Trig", ""]);
    rows.extend([&["Muro", "450"] as &[&str]; 4]);
    assert_eq!(tables(&blocks), [table(&rows)]);
}
