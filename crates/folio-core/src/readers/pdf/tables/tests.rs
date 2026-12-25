use crate::model::{Block, Inline};
use crate::readers::pdf::figures::test_drawing::{
    PROSE, alts, book, drawn, outline, page_of, prose, read, shown,
};
use crate::readers::pdf::test_pdf::{Text, Writer, text};

pub fn words(cell: &str) -> Vec<Inline> {
    match cell {
        "" => Vec::new(),
        cell => vec![Inline::Text(cell.to_string())],
    }
}

pub fn table(rows: &[&[&str]]) -> Block {
    let row = |row: &&[&str]| row.iter().map(|cell| words(cell)).collect();
    Block::Table {
        rows: rows.iter().map(row).collect(),
    }
}

pub fn tables(blocks: &[Block]) -> Vec<Block> {
    let is_table = |block: &&Block| matches!(block, Block::Table { .. });
    blocks.iter().filter(is_table).cloned().collect()
}

/// The blocks of a page of prose, the drawing `rules` and `texts`.
pub fn page(rules: &str, texts: &[Text]) -> Vec<Block> {
    book(&page_of(&[
        shown(&[prose(700.0)]),
        drawn(rules),
        shown(texts),
    ]))
}

/// Two columns and three rows of cells.
pub const GRID: &str = "100 580 80 30 re S 180 580 80 30 re S 100 550 80 30 re S \
     180 550 80 30 re S 100 520 80 30 re S 180 520 80 30 re S";

#[test]
fn book_keeps_a_ruled_grid_as_a_table() {
    let cells = [
        text("Item", 110.0, 590.0),
        text("Total", 190.0, 590.0),
        text("Portao", 110.0, 560.0),
        text("900", 190.0, 560.0),
        text("Muro", 110.0, 530.0),
        text("450", 190.0, 530.0),
    ];
    let rows = table(&[&["Item", "Total"], &["Portao", "900"], &["Muro", "450"]]);

    assert_eq!(tables(&page(GRID, &cells)), [rows]);
}

/// Level rules from 100 to 400 points across, at each of `heights`.
pub fn rules(heights: &[u32]) -> String {
    let rule = |y: &u32| format!("100 {y} m 400 {y} l S ");
    heights.iter().map(rule).collect()
}

/// A row of two cells with its baseline at `y`.
pub fn pair(left: &str, right: &str, y: f64) -> [Text; 2] {
    [text(left, 110.0, y), text(right, 250.0, y)]
}

#[test]
fn book_keeps_a_table_with_rules_only_between_rows() {
    let cells = [
        pair("Item", "Total", 590.0),
        pair("Portao", "900", 560.0),
        pair("Muro", "450", 530.0),
    ]
    .concat();
    let rows = table(&[&["Item", "Total"], &["Portao", "900"], &["Muro", "450"]]);

    assert_eq!(tables(&page(&rules(&[610, 580, 550, 520]), &cells)), [rows]);
}

#[test]
fn book_splits_the_rows_of_a_table_ruled_only_at_its_header() {
    let mut cells = [
        pair("Item", "Estado", 590.0),
        pair("Portao", "pintado com", 560.0),
        pair("Muro", "novo", 532.0),
    ]
    .concat();
    cells.insert(4, text("tinta cinza", 250.0, 546.0));
    let rows = table(&[
        &["Item", "Estado"],
        &["Portao", "pintado com tinta cinza"],
        &["Muro", "novo"],
    ]);

    assert_eq!(tables(&page(&rules(&[610, 580, 520]), &cells)), [rows]);
}

/// Rules at the top, under the header and at the bottom, and a divider
/// drawn from top to bottom.
pub fn columns_only() -> String {
    format!("{}230 520 m 230 610 l S", rules(&[610, 580, 520]))
}

#[test]
fn book_splits_the_rows_of_a_grid_ruled_only_by_columns() {
    let cells = [
        pair("Item", "Total", 590.0),
        pair("Portao", "900", 560.0),
        pair("Muro", "450", 546.0),
        pair("Teto", "300", 532.0),
    ]
    .concat();
    let rows = table(&[
        &["Item", "Total"],
        &["Portao", "900"],
        &["Muro", "450"],
        &["Teto", "300"],
    ]);

    assert_eq!(tables(&page(&columns_only(), &cells)), [rows]);
}

#[test]
fn book_keeps_an_empty_cell() {
    let cells = [
        text("Item", 110.0, 590.0),
        text("Total", 190.0, 590.0),
        text("Portao", 110.0, 560.0),
        text("Muro", 110.0, 530.0),
        text("450", 190.0, 530.0),
    ];
    let rows = table(&[&["Item", "Total"], &["Portao", ""], &["Muro", "450"]]);

    assert_eq!(tables(&page(GRID, &cells)), [rows]);
}

/// [`columns_only`] with room for a cell of four lines.
pub fn tall_columns() -> String {
    format!("{}230 500 m 230 610 l S", rules(&[610, 580, 500]))
}

/// The texts of a table with a cell of four lines.
fn joined_cells() -> [Text; 9] {
    [
        text("propriedade", 110.0, 590.0),
        text("Nota", 250.0, 590.0),
        text("Portao", 110.0, 560.0),
        text("a funcao", 250.0, 560.0),
        text("total_geral()", 310.0, 560.0).mono(),
        text("devolve", 250.0, 546.0).italic(),
        text("proprie-", 250.0, 532.0),
        text("dade.", 250.0, 518.0),
        text("Um guarda-chuva e um bem-estar.", 72.0, 300.0),
    ]
}

/// What the cell of four lines of [`joined_cells`] reads as.
fn joined_note() -> Vec<Inline> {
    vec![
        Inline::Text("a funcao ".to_string()),
        Inline::Code("total_geral()".to_string()),
        Inline::Text(" ".to_string()),
        Inline::Italic(vec![Inline::Text("devolve".to_string())]),
        Inline::Text(" propriedade.".to_string()),
    ]
}

#[test]
fn book_joins_the_lines_of_a_cell() {
    // The book writes compounds, so a cut word it never writes whole keeps
    // its hyphen; only a cell writes this one whole.
    let cells = joined_cells();
    let note = joined_note();
    let rows = Block::Table {
        rows: vec![
            vec![words("propriedade"), words("Nota")],
            vec![words("Portao"), note],
        ],
    };

    assert_eq!(tables(&page(&tall_columns(), &cells)), [rows]);
}

/// The texts of a table with a list in a cell.
fn bulleted_cells() -> [Text; 6] {
    [
        text("Item", 110.0, 590.0),
        text("Nota", 250.0, 590.0),
        text("Portao", 110.0, 560.0),
        text("Falta:", 250.0, 560.0),
        text("• tinta", 250.0, 546.0),
        text("• prego", 250.0, 532.0),
    ]
}

#[test]
fn book_breaks_the_line_before_a_bullet_in_a_cell() {
    let cells = bulleted_cells();
    let note = vec![
        Inline::Text("Falta:".to_string()),
        Inline::LineBreak,
        Inline::Text("• tinta".to_string()),
        Inline::LineBreak,
        Inline::Text("• prego".to_string()),
    ];
    let rows = Block::Table {
        rows: vec![
            vec![words("Item"), words("Nota")],
            vec![words("Portao"), note],
        ],
    };

    assert_eq!(tables(&page(&tall_columns(), &cells)), [rows]);
}

/// What each block is, a table being "table".
pub fn sketch(blocks: &[Block]) -> Vec<String> {
    let name = |block: String| match block.starts_with("Table") {
        true => "table".to_string(),
        false => block,
    };
    outline(blocks).into_iter().map(name).collect()
}

/// The six cells of [`GRID`].
pub fn cells() -> Vec<Text> {
    [["Item", "Total"], ["Portao", "900"], ["Muro", "450"]]
        .iter()
        .zip([590.0, 560.0, 530.0])
        .flat_map(|(row, y)| [text(row[0], 110.0, y), text(row[1], 190.0, y)])
        .collect()
}

#[test]
fn book_puts_a_table_where_the_page_has_it() {
    // The page draws the table after the prose below it.
    let pdf = page_of(&[
        shown(&[prose(700.0), prose(450.0)]),
        drawn(GRID),
        shown(&cells()),
    ]);

    assert_eq!(sketch(&book(&pdf)), [PROSE, "table", PROSE]);
}

/// Two rows of three cells.
fn three_columns() -> Vec<Text> {
    let cells = [
        ["Item", "Total", "Nota"].map(String::from),
        ["Muro", "450", "nova"].map(String::from),
    ];
    cells
        .iter()
        .zip([590.0, 560.0])
        .flat_map(|(row, y)| {
            [110.0, 210.0, 310.0]
                .iter()
                .zip(row)
                .map(move |(x, cell)| text(cell, *x, y))
        })
        .collect()
}

#[test]
fn book_keeps_the_paragraph_below_a_table_out_of_it() {
    // Three ruled columns, and one more rule under the paragraph.
    let rules = format!(
        "{}200 550 m 200 610 l S 300 550 m 300 610 l S",
        rules(&[610, 580, 550, 500])
    );
    let mut texts = three_columns();
    texts.push(text("Ver o anexo no fim da ata.", 112.0, 520.0));
    let blocks = page(&rules, &texts);

    let rows = table(&[&["Item", "Total", "Nota"], &["Muro", "450", "nova"]]);
    assert_eq!(tables(&blocks), [rows]);
    assert_eq!(
        sketch(&blocks),
        [PROSE, "table", "Ver o anexo no fim da ata."]
    );
}

/// A grid of one row: two rules and a divider.
pub fn one_row() -> String {
    format!("{}230 580 m 230 610 l S", rules(&[610, 580]))
}

#[test]
fn book_keeps_a_table_of_one_row_with_a_caption() {
    let mut texts = pair("Item", "Total", 590.0).to_vec();
    texts.push(text("Table 1: the parts", 100.0, 625.0));
    let blocks = page(&one_row(), &texts);

    assert_eq!(tables(&blocks), [table(&[&["Item", "Total"]])]);
}

#[test]
fn book_keeps_a_table_of_one_row_without_a_caption_as_text() {
    let blocks = page(&one_row(), &pair("Item", "Total", 590.0));

    assert_eq!(sketch(&blocks), [PROSE, "Item Total"]);
}

#[test]
fn book_draws_a_table_with_a_merged_cell() {
    // The rule across the right column only: the left cell spans two rows.
    let rules = format!(
        "{}230 550 m 400 550 l S 230 520 m 230 610 l S",
        rules(&[610, 580, 520])
    );
    let texts = [
        pair("Item", "Total", 590.0).to_vec(),
        pair("Muro", "450", 560.0).to_vec(),
        vec![text("900", 250.0, 530.0)],
    ]
    .concat();
    let blocks = page(&rules, &texts);

    assert_eq!(sketch(&blocks), [PROSE, "image/png"]);
    assert_eq!(alts(&blocks), ["Item Total\nMuro 450\n900"]);
}

#[test]
fn book_draws_a_table_with_indented_code_in_a_cell() {
    let texts = [
        pair("Item", "Code", 590.0).to_vec(),
        vec![
            text("Portao", 110.0, 560.0),
            text("if total > limit {", 250.0, 560.0).mono(),
            text("return limit;", 280.0, 546.0).mono(),
            text("}", 250.0, 532.0).mono(),
        ],
    ]
    .concat();
    let blocks = page(&tall_columns(), &texts);

    assert_eq!(sketch(&blocks), [PROSE, "image/png"]);
}

#[test]
fn book_draws_a_table_with_a_letter_over_a_column_rule() {
    // The last letter of the first word of the body runs over the divider.
    let texts = [
        pair("Item", "Total", 590.0).to_vec(),
        vec![
            text("Portao de ferro W", 137.0, 550.0),
            text("900", 300.0, 550.0),
        ],
    ]
    .concat();
    let blocks = page(&columns_only(), &texts);

    assert_eq!(sketch(&blocks), [PROSE, "image/png"]);
}

#[test]
fn book_keeps_a_listing_with_a_background_for_each_line_as_code() {
    let background = "0.9 g 100 585 300 15 re f 100 570 300 15 re f 100 555 300 15 re f 0 g";
    let lines: Vec<Text> = [
        ("let total = 1;", 589.0),
        ("let limit = 2;", 574.0),
        ("total += limit;", 559.0),
    ]
    .iter()
    .flat_map(|&(code, y)| [text(code, 110.0, y).mono(), text("// ok", 300.0, y).mono()])
    .collect();
    let pdf = page_of(&[shown(&[prose(700.0)]), drawn(background), shown(&lines)]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_a_frame_of_one_column_as_text() {
    // A frame with a rule under its title, and a divider nowhere.
    let frame = "100 520 300 90 re S 100 580 m 400 580 l S";
    let texts = [
        text("Attention", 110.0, 590.0),
        text("Portaofechado", 110.0, 560.0),
        text("Murocaiado", 110.0, 540.0),
    ];
    let blocks = page(frame, &texts);

    assert_eq!(tables(&blocks), []);
    assert_eq!(alts(&blocks), Vec::<String>::new());
}

#[test]
fn book_keeps_boxes_of_contents_lines_as_text() {
    let lines = [
        ("Intro", "1", 596.0),
        ("Portao", "3", 576.0),
        ("Muro", "7", 562.0),
        ("Teto", "9", 548.0),
        ("Piso", "12", 526.0),
        ("Anexo", "15", 506.0),
    ];
    let texts: Vec<Text> = lines
        .iter()
        .flat_map(|&(title, number, y)| pair(title, number, y))
        .collect();
    let blocks = page(&rules(&[610, 590, 540, 520, 500]), &texts);

    assert_eq!(tables(&blocks), []);
}

#[test]
fn book_keeps_a_figure_of_boxes_with_arrows_as_a_figure() {
    // The boxes of the grid, with a slanted arrow from one to another.
    let drawing = format!("{GRID} 150 590 m 200 565 l S 200 565 m 190 566 l 195 573 l f");
    let blocks = page(&drawing, &cells());

    assert_eq!(sketch(&blocks), [PROSE, "image/png"]);
}

#[test]
fn book_takes_a_rule_that_goes_on_under_a_word_for_a_border() {
    // The rule between the rows is drawn in two pieces, the first right
    // under a word.
    let drawing = "100 610 m 400 610 l S 100 557 m 150 557 l S 153 557 m 400 557 l S \
                   100 520 m 400 520 l S";
    let texts = [
        text("Portaofechado", 100.0, 560.0),
        text("900", 250.0, 560.0),
        text("Muro", 110.0, 535.0),
        text("450", 250.0, 535.0),
    ];
    let rows = table(&[&["Portaofechado", "900"], &["Muro", "450"]]);

    assert_eq!(tables(&page(drawing, &texts)), [rows]);
}

#[test]
fn book_does_not_join_a_table_with_the_next_page() {
    // A sentence left open above the table, and lower case on the next page.
    let open = text(
        "Aos dez dias do mes de marco reuniu-se a assembleia geral e",
        72.0,
        700.0,
    );
    let first = [shown(&[open]), drawn(GRID), shown(&cells())].concat();
    let next = shown(&[text("aprovou as contas do ano.", 72.0, 700.0)]);
    let mut writer = Writer::default();
    writer.document(&[first, next], "", "<< >>");

    assert_eq!(
        sketch(&book(&writer.finish())),
        [
            "Aos dez dias do mes de marco reuniu-se a assembleia geral e",
            "table",
            "PageBreak",
            "aprovou as contas do ano.",
        ]
    );
}

#[test]
fn read_pdf_still_reads_a_table_as_text() {
    let pdf = page_of(&[shown(&[prose(700.0)]), drawn(GRID), shown(&cells())]);

    assert_eq!(
        sketch(&read(&pdf)),
        [PROSE, "Item Total", "Portao 900", "Muro 450"]
    );
}
