use super::*;

/// A cell holding one paragraph with `text`.
fn cell(text: &str) -> String {
    format!("<table:table-cell><text:p>{text}</text:p></table:table-cell>")
}

fn row(cells: &str) -> String {
    format!("<table:table-row>{cells}</table:table-row>")
}

fn table(rows: &str) -> String {
    format!(r#"<table:table table:name="T1">{rows}</table:table>"#)
}

/// A model cell with `text`.
fn model_cell(text: &str) -> Vec<Inline> {
    vec![Inline::Text(text.to_string())]
}

#[test]
fn table_rows_and_cells_become_a_table() {
    let rows = row(&(cell("A") + &cell("B"))) + &row(&(cell("C") + &cell("D")));
    let expected = Block::Table {
        rows: vec![
            vec![model_cell("A"), model_cell("B")],
            vec![model_cell("C"), model_cell("D")],
        ],
    };
    assert_eq!(blocks(&table(&rows)), [expected]);
}

#[test]
fn header_rows_are_table_rows() {
    let header = format!(
        "<table:table-header-rows>{}</table:table-header-rows>",
        row(&cell("Cab"))
    );
    let rows = header + &row(&cell("Corpo"));
    let expected = Block::Table {
        rows: vec![vec![model_cell("Cab")], vec![model_cell("Corpo")]],
    };
    assert_eq!(blocks(&table(&rows)), [expected]);
}

#[test]
fn cell_paragraphs_join_with_line_breaks() {
    let text = "<table:table-cell><text:p>Um</text:p><text:p>Dois</text:p></table:table-cell>";
    let joined = vec![
        Inline::Text("Um".to_string()),
        Inline::LineBreak,
        Inline::Text("Dois".to_string()),
    ];
    let expected = Block::Table {
        rows: vec![vec![joined]],
    };
    assert_eq!(blocks(&table(&row(text))), [expected]);
}

#[test]
fn covered_cell_becomes_an_empty_cell() {
    let covered = "<table:covered-table-cell/>";
    let rows = row(&(cell("A") + covered + &cell("B")));
    let expected = Block::Table {
        rows: vec![vec![model_cell("A"), vec![], model_cell("B")]],
    };
    assert_eq!(blocks(&table(&rows)), [expected]);
}

#[test]
fn repeated_columns_and_rows_repeat_cells() {
    let repeated = r#"<table:table-cell table:number-columns-repeated="3"><text:p>x</text:p></table:table-cell>"#;
    let repeated_row = format!(
        r#"<table:table-row table:number-rows-repeated="2">{repeated}{}</table:table-row>"#,
        cell("y")
    );
    let line = vec![
        model_cell("x"),
        model_cell("x"),
        model_cell("x"),
        model_cell("y"),
    ];
    let expected = Block::Table {
        rows: vec![line.clone(), line],
    };
    assert_eq!(blocks(&table(&repeated_row)), [expected]);
}

const EMPTY_CELLS: &str = r#"<table:table-cell table:number-columns-repeated="5"/>"#;
const EMPTY_ROWS: &str = r#"<table:table-row table:number-rows-repeated="7"><table:table-cell table:number-columns-repeated="5"/></table:table-row>"#;

#[test]
fn trailing_empty_repetitions_are_dropped() {
    let rows = row(&(cell("A") + EMPTY_CELLS)) + &row(&(cell("B") + EMPTY_CELLS)) + EMPTY_ROWS;
    let expected = Block::Table {
        rows: vec![vec![model_cell("A")], vec![model_cell("B")]],
    };
    assert_eq!(blocks(&table(&rows)), [expected]);
}

#[test]
fn cells_past_a_million_are_read_failed() {
    let big = r#"<table:table-row table:number-rows-repeated="1000001"><table:table-cell><text:p>x</text:p></table:table-cell></table:table-row>"#;
    assert!(is_read_failed(read_odt(&odt(&table(big)))));
}

#[test]
fn dropped_trailing_repetitions_do_not_count_toward_the_limit() {
    let wide = r#"<table:table-cell table:number-columns-repeated="2000000"/>"#;
    let tall = format!(
        r#"<table:table-row table:number-rows-repeated="2000000">{wide}</table:table-row>"#
    );
    let rows = row(&(cell("A") + wide)) + &tall;
    let expected = Block::Table {
        rows: vec![vec![model_cell("A")]],
    };
    assert_eq!(blocks(&table(&rows)), [expected]);
}

#[test]
fn table_without_rows_is_dropped() {
    assert_eq!(blocks(&table(EMPTY_ROWS)), []);
}

#[test]
fn annotations_in_cells_are_not_text() {
    let note = r#"<text:note text:note-class="footnote"><text:note-body><text:p>Nota</text:p></text:note-body></text:note>"#;
    let annotation = "<office:annotation><text:p>Comentário</text:p></office:annotation>";
    let shape = "<draw:custom-shape><text:p>Forma</text:p></draw:custom-shape>";
    let text = format!(
        "<table:table-cell>{annotation}{note}{shape}<text:p>Texto</text:p></table:table-cell>"
    );
    let expected = Block::Table {
        rows: vec![vec![model_cell("Texto")]],
    };
    assert_eq!(blocks(&table(&row(&text))), [expected]);
}

#[test]
fn empty_cell_paragraphs_add_no_line_breaks() {
    let text = "<table:table-cell><text:p>Um</text:p><text:p/><text:p>Dois</text:p><text:p/></table:table-cell>";
    let joined = vec![
        Inline::Text("Um".to_string()),
        Inline::LineBreak,
        Inline::Text("Dois".to_string()),
    ];
    let expected = Block::Table {
        rows: vec![vec![joined]],
    };
    assert_eq!(blocks(&table(&row(text))), [expected]);
}

#[test]
fn cell_paragraph_style_emphasis_applies_to_its_text() {
    let styles = r#"<style:style style:name="Cab" style:family="paragraph"><style:text-properties fo:font-weight="bold"/></style:style>"#;
    let text =
        r#"<table:table-cell><text:p text:style-name="Cab">Título</text:p></table:table-cell>"#;
    let bold = vec![Inline::Bold(vec![Inline::Text("Título".to_string())])];
    let expected = Block::Table {
        rows: vec![vec![bold]],
    };
    assert_eq!(blocks_styled(styles, &table(&row(text))), [expected]);
}

#[test]
fn repeated_cell_text_past_the_size_limit_is_read_failed() {
    let text = "x".repeat(1024 * 1024);
    let repeated = format!(
        r#"<table:table-cell table:number-columns-repeated="200"><text:p>{text}</text:p></table:table-cell>"#
    );
    assert!(is_read_failed(read_odt(&odt(&table(&row(&repeated))))));
}

#[test]
fn repeated_line_breaks_past_the_size_limit_are_read_failed() {
    let breaks = "<text:line-break/>".repeat(1000);
    let inline_size = std::mem::size_of::<Inline>() as u64;
    let columns = crate::size_limit::MAX_DOCUMENT_BYTES / inline_size / 1000 + 10;
    let repeated = format!(
        r#"<table:table-cell table:number-columns-repeated="{columns}"><text:p>{breaks}</text:p></table:table-cell>"#
    );
    assert!(is_read_failed(read_odt(&odt(&table(&row(&repeated))))));
}

#[test]
fn rows_without_cells_repeated_past_the_limit_are_read_failed() {
    let empty = r#"<table:table-row table:number-rows-repeated="1000000000000"/>"#;
    let rows = format!("{empty}{}", row(&cell("x")));
    assert!(is_read_failed(read_odt(&odt(&table(&rows)))));
}

#[test]
fn text_box_in_a_cell_joins_the_cell_lines() {
    let text_box = "<draw:frame><draw:text-box><text:p>Caixa</text:p></draw:text-box></draw:frame>";
    let picture = r#"<draw:frame><draw:image xlink:href="Pictures/a.png"/></draw:frame>"#;
    let cell =
        format!("<table:table-cell><text:p>Texto{text_box}{picture}</text:p></table:table-cell>");

    let blocks = blocks(&table(&row(&cell)));

    let joined = vec![
        Inline::Text("Texto".to_string()),
        Inline::LineBreak,
        Inline::Text("Caixa".to_string()),
    ];
    assert_eq!(
        blocks,
        [Block::Table {
            rows: vec![vec![joined]]
        }]
    );
}
