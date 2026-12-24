use crate::model::{Block, Inline};
use crate::readers::pdf::read_pdf;
use crate::readers::pdf::test_pdf::{Text, Writer, content, pdf, text};

fn blocks(page: Vec<Text>) -> Vec<Block> {
    read_pdf(&pdf(&[page]), None).unwrap().blocks
}

fn para(text: &str) -> Block {
    Block::Paragraph(vec![Inline::Text(text.to_string())])
}

#[test]
fn read_pdf_leaves_out_text_above_the_visible_page() {
    let page = vec![
        text("revision 3b600c", 72.0, 810.0),
        text("Corpo", 72.0, 700.0),
    ];

    assert_eq!(blocks(page), [para("Corpo")]);
}

#[test]
fn read_pdf_leaves_out_text_beside_the_visible_page() {
    let page = vec![
        text("esquerda", -100.0, 750.0),
        text("Corpo", 72.0, 700.0),
        text("direita", 700.0, 650.0),
    ];

    assert_eq!(blocks(page), [para("Corpo")]);
}

#[test]
fn read_pdf_keeps_text_cut_by_the_edge_of_the_page() {
    // One glyph per page, each across an edge of the 612 × 792 page. The
    // mirrored one starts outside and runs into it, so it ends left of
    // where it starts.
    let pages = [
        text("A", 72.0, 794.0),
        text("B", 72.0, -2.0),
        text("C", -4.0, 700.0),
        text("D", 608.0, 700.0),
        text("E", 616.0, 700.0).scaled(-100.0),
    ];

    let read = pages.map(|shown| blocks(vec![shown]));

    assert_eq!(
        read,
        ["A", "B", "C", "D", "E"].map(|letter| vec![para(letter)])
    );
}

#[test]
fn read_pdf_keeps_the_end_of_a_line_that_runs_off_the_page() {
    let line = "Uma linha que começa dentro da página e termina depois da borda direita dela.";

    assert_eq!(blocks(vec![text(line, 400.0, 700.0)]), [para(line)]);
}

/// The blocks of a one page PDF that shows `stream`, with `entries` added
/// to the page dictionary.
fn blocks_of_page(entries: &str, stream: Vec<u8>) -> Vec<Block> {
    let mut writer = Writer::default();
    writer.document(&[stream], "", "<< >>");
    for object in &mut writer.objects {
        let body = String::from_utf8_lossy(object).into_owned();
        if body.contains("/Type /Page ") {
            *object = body
                .replacen("<<", &format!("<< {entries}"), 1)
                .into_bytes();
        }
    }
    read_pdf(&writer.finish(), None).unwrap().blocks
}

#[test]
fn read_pdf_follows_the_crop_box_of_the_page() {
    let stream = content(&[
        text("acima do corte", 200.0, 700.0),
        text("Corpo", 200.0, 500.0),
        text("fora", 20.0, 400.0),
    ]);

    assert_eq!(
        blocks_of_page("/CropBox [100 0 612 600]", stream),
        [para("Corpo")]
    );
}

#[test]
fn read_pdf_follows_the_visible_area_of_a_rotated_page() {
    // Shown a quarter turned, 792 × 612: `x` of the file runs down the page
    // and `y` across it. Each text reads upright there.
    let stream = [
        ("Corpo", 300, 650),
        ("direita", 400, 810),
        ("abaixo", 700, 100),
    ]
    .map(|(word, x, y)| format!("BT /F1 12 Tf 0 1 -1 0 {x} {y} Tm ({word}) Tj ET\n"))
    .concat();

    assert_eq!(
        blocks_of_page("/Rotate 90", stream.into_bytes()),
        [para("Corpo")]
    );
}

const IMAGE: &str =
    "/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8";

/// The blocks of a one page PDF that shows `stream`, where `/Im1` draws a
/// gray image.
fn blocks_with_image(stream: Vec<u8>) -> Vec<Block> {
    let mut writer = Writer::default();
    let image = writer.stream(IMAGE, &[0, 255, 255, 0]);
    let resources = format!("/XObject << /Im1 {image} 0 R >>");
    writer.document(&[stream], &resources, "<< >>");
    read_pdf(&writer.finish(), None).unwrap().blocks
}

/// The stream that draws a 100 pt square image at (`x`, `y`).
fn image_at(x: i32, y: i32) -> Vec<u8> {
    format!("q 100 0 0 100 {x} {y} cm /Im1 Do Q\n").into_bytes()
}

#[test]
fn read_pdf_leaves_out_an_image_outside_the_visible_page() {
    let mut stream = content(&[text("Corpo", 72.0, 700.0)]);
    stream.extend(image_at(100, 900));
    stream.extend(image_at(-200, 400));

    assert_eq!(blocks_with_image(stream), [para("Corpo")]);
}

#[test]
fn read_pdf_keeps_a_listing_whole_around_text_outside_the_page() {
    let code = |line: &str, y| text(line, 72.0, y).mono();
    // Drawn between two lines of the listing, above the page.
    let page = vec![
        text("A rotina soma as parcelas.", 72.0, 700.0),
        code("let total = a + b;", 660.0),
        code("revision 3b600c, date 29 Sep 2015", 810.0),
        code("print(total);", 646.0),
        text("Depois disso o programa termina.", 72.0, 600.0),
    ];
    let listing = Block::Code {
        language: None,
        text: "let total = a + b;\nprint(total);".to_string(),
    };
    let expected = [
        para("A rotina soma as parcelas."),
        listing,
        para("Depois disso o programa termina."),
    ];

    assert_eq!(blocks(page), expected);
}

#[test]
fn read_pdf_keeps_an_image_in_place_when_text_outside_the_page_goes() {
    let mut stream = content(&[
        text("revision 3b600c", 72.0, 810.0),
        text("Antes", 72.0, 700.0),
    ]);
    stream.extend(image_at(100, 400));
    stream.extend(content(&[text("Depois", 72.0, 200.0)]));

    let read = blocks_with_image(stream);

    assert!(
        matches!(
            &read[..],
            [before, Block::Image { .. }, after]
                if *before == para("Antes") && *after == para("Depois")
        ),
        "{read:?}"
    );
}
