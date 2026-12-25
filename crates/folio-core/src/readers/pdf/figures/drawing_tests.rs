use super::test_drawing::*;
use crate::model::{Block, Inline};
use crate::readers::pdf::test_pdf::{Writer, text};

/// Two slanted strokes, from (100, 500) up to (150, 600) and down to (200,
/// 500), from the bottom left of the page.
fn peak() -> Vec<u8> {
    drawn("100 500 m 150 600 l S 150 600 m 200 500 l S")
}

/// A peak of 40 by 40 points.
fn icon() -> Vec<u8> {
    drawn("100 500 m 120 540 l S 120 540 m 140 500 l S")
}

/// A PDF with a page for each content.
fn pages_of(pages: &[Vec<u8>]) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.document(pages, "", "<< >>");
    writer.finish()
}

#[test]
fn book_keeps_a_drawing_without_a_caption_as_an_image() {
    let pdf = page_of(&[shown(&[prose(700.0)]), peak()]);

    assert_eq!(outline(&book(&pdf)), [PROSE, "image/png"]);
}

#[test]
fn book_puts_a_drawing_without_a_caption_where_the_page_has_it() {
    // The drawing is between the two lines, but drawn after both.
    let pdf = page_of(&[shown(&[prose(700.0), prose(300.0)]), peak()]);

    assert_eq!(outline(&book(&pdf)), [PROSE, "image/png", PROSE]);
}

#[test]
fn book_puts_the_labels_of_a_drawing_without_a_caption_in_its_alternative_text() {
    // One slanted stroke: with its labels, it is a drawing.
    let labels = [text("Load", 125.0, 540.0), text("Store", 130.0, 489.0)];
    let pdf = page_of(&[shown(&[prose(700.0)]), roof(), shown(&labels)]);

    let blocks = book(&pdf);

    assert_eq!(outline(&blocks), [PROSE, "image/png"]);
    assert_eq!(alts(&blocks), ["Load\nStore"]);
}

#[test]
fn book_keeps_boxes_joined_by_straight_arrows_as_an_image() {
    let boxes = "170 560 60 30 re S 100 500 60 30 re S 240 500 60 30 re S";
    let arrows = "200 560 m 200 545 l S 130 545 m 270 545 l S \
                  130 545 m 130 530 l S 270 545 m 270 530 l S";
    let labels = [
        text("Start", 185.0, 570.0),
        text("Read", 115.0, 510.0),
        text("Write", 255.0, 510.0),
    ];
    let parts = [
        shown(&[prose(700.0)]),
        drawn(boxes),
        drawn(arrows),
        shown(&labels),
    ];
    let pdf = page_of(&parts);

    let blocks = book(&pdf);

    assert_eq!(outline(&blocks), [PROSE, "image/png"]);
    assert_eq!(alts(&blocks), ["Start\nRead Write"]);
}

#[test]
fn book_keeps_a_framed_listing_as_text() {
    // Three blocks of code, each in a frame as wide as the column.
    let frames = drawn("80 580 320 50 re S 80 520 320 50 re S 80 460 320 50 re S");
    let code: Vec<_> = [600.0, 540.0, 480.0]
        .iter()
        .map(|&y| text("let total = count + 1;", 100.0, y).mono())
        .collect();
    let around = shown(&[prose(700.0), prose(400.0)]);
    let pdf = page_of(&[around, frames, shown(&code)]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_the_background_of_code_in_a_sentence_as_text() {
    // Three lines of a paragraph, each with a word of code on a gray box.
    let backgrounds = drawn("0.9 g 212 656 40 14 re f 212 636 40 14 re f 212 616 40 14 re f 0 g");
    let line = |y: f64| {
        [
            text("Aos dez dias do mes de", 72.0, y),
            text("count", 214.0, y).mono(),
            text("reuniu-se a assembleia geral.", 256.0, y),
        ]
    };
    let lines = [line(660.0), line(640.0), line(620.0)].concat();
    let pdf = page_of(&[backgrounds, shown(&[prose(700.0)]), shown(&lines)]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_a_ruled_table_out_of_the_drawings() {
    // Two columns and three rows of cells.
    let cells = drawn(
        "100 580 80 30 re S 180 580 80 30 re S 100 550 80 30 re S \
         180 550 80 30 re S 100 520 80 30 re S 180 520 80 30 re S",
    );
    let words: Vec<_> = [590.0, 560.0, 530.0]
        .iter()
        .flat_map(|&y| [text("Item", 110.0, y), text("Total", 190.0, y)])
        .collect();
    let pdf = page_of(&[shown(&[prose(700.0)]), cells, shown(&words)]);

    let cell = |word: &str| vec![Inline::Text(word.to_string())];
    let row = || vec![cell("Item"), cell("Total")];
    let prose = vec![Inline::Text(PROSE.to_string())];
    let rows = vec![row(), row(), row()];
    assert_eq!(book(&pdf), [Block::Paragraph(prose), Block::Table { rows }]);
}

#[test]
fn book_keeps_the_header_of_a_table_as_text() {
    let cells = drawn("100 580 80 30 re S 180 580 80 30 re S 260 580 80 30 re S");
    let words = [
        text("Name", 110.0, 590.0),
        text("Item", 190.0, 590.0),
        text("Total", 270.0, 590.0),
    ];
    let pdf = page_of(&[shown(&[prose(700.0)]), cells, shown(&words)]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_stripes_without_text_out() {
    // Three bars from side to side, with nothing written on them.
    let bars = drawn("100 560 200 20 re f 100 535 200 20 re f 100 510 200 20 re f");
    let pdf = page_of(&[shown(&[prose(700.0)]), bars]);

    assert_eq!(outline(&book(&pdf)), [PROSE]);
}

#[test]
fn book_draws_a_listing_with_an_arrow_over_it_whole() {
    // The arrow is over the first two of five lines of code.
    let arrow = drawn("180 620 m 210 648 l S 210 648 m 192 642 l S");
    let code: Vec<_> = [640.0, 620.0, 600.0, 580.0, 560.0]
        .iter()
        .map(|&y| text("let total = count + 1;", 100.0, y).mono())
        .collect();
    // Enough prose that the monospaced font is not the font of the text.
    let around = shown(&[prose(700.0), prose(400.0)]);
    let pdf = page_of(&[around, arrow, shown(&code)]);

    let blocks = book(&pdf);

    assert_eq!(outline(&blocks), [PROSE, "image/png", PROSE]);
    assert_eq!(alts(&blocks), [["let total = count + 1;"; 5].join("\n")]);
}

#[test]
fn book_ignores_a_small_drawing_repeated_on_many_pages() {
    // The same icon, 40 by 40 points, on three pages.
    let page = [shown(&[prose(700.0)]), icon()].concat();
    let pdf = pages_of(&[page.clone(), page.clone(), page]);

    assert_eq!(
        outline(&book(&pdf)),
        [PROSE, "PageBreak", PROSE, "PageBreak", PROSE]
    );
}

#[test]
fn book_keeps_a_small_drawing_of_a_single_page() {
    let pdf = page_of(&[shown(&[prose(700.0)]), icon()]);

    assert_eq!(outline(&book(&pdf)), [PROSE, "image/png"]);
}

#[test]
fn book_draws_a_captioned_figure_once() {
    let caption = text(CAPTION, 72.0, 470.0);
    let pdf = page_of(&[shown(&[prose(700.0)]), peak(), shown(&[caption])]);

    assert_eq!(outline(&book(&pdf)), [PROSE, "image/png", CAPTION]);
}

#[test]
fn read_pdf_still_leaves_drawings_without_a_caption_out() {
    let pdf = page_of(&[shown(&[prose(700.0)]), peak()]);

    assert_eq!(outline(&read(&pdf)), [PROSE]);
}

/// A gray raster image of 200 by 100 points, a band along its foot, slanted
/// strokes on it and a title over the band.
fn titled_picture() -> Vec<u8> {
    let mut writer = Writer::default();
    let dict = "/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8";
    let image = writer.stream(dict, &[0, 85, 170, 255]);
    let parts = [
        shown(&[prose(700.0), prose(400.0)]),
        drawn("q 200 0 0 100 100 500 cm /Im1 Do Q"),
        drawn("0.5 g 100 500 200 30 re f 0 g"),
        drawn("110 505 m 130 525 l S 270 505 m 290 525 l S"),
        shown(&[text("Statements", 150.0, 510.0).size(18.0)]),
    ];
    let resources = format!("/XObject << /Im1 {image} 0 R >>");
    writer.document(&[parts.concat()], &resources, "<< >>");
    writer.finish()
}

#[test]
fn book_keeps_a_title_drawn_over_a_picture_as_text() {
    let pdf = titled_picture();

    let (blocks, plain) = (book(&pdf), read(&pdf));

    assert_eq!(outline(&blocks), outline(&plain));
    let picture = |found: &[Block]| found.iter().find_map(bytes_of).cloned();
    assert_eq!(picture(&blocks), picture(&plain));
}

#[test]
fn book_draws_what_is_beside_a_title_without_it() {
    let title = text("Statements", 120.0, 608.0).size(18.0);
    let pdf = page_of(&[shown(&[prose(700.0)]), peak(), shown(&[title])]);

    let blocks = book(&pdf);

    assert_eq!(alts(&blocks), [""]);
    assert_eq!(
        outline(&blocks)[..],
        [PROSE, &heading("Statements"), "image/png"]
    );
}

/// The sketch of a first-level heading.
fn heading(title: &str) -> String {
    format!("Heading {{ level: 1, content: [Text({title:?})] }}")
}

/// [`page_of`] with an outline of one entry, `title`.
fn outlined(parts: &[Vec<u8>], title: &str) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.document(&[parts.concat()], "", "<< >>");
    let root = writer.objects.len() + 1;
    let entry = root + 1;
    writer.add(format!("<< /Type /Outlines /First {entry} 0 R >>"));
    writer.add(format!("<< /Title ({title}) >>"));
    let catalog = format!("<< /Type /Catalog /Pages 2 0 R /Outlines {root} 0 R >>");
    writer.objects[0] = catalog.into_bytes();
    writer.finish()
}

#[test]
fn book_draws_large_labels_the_outline_does_not_have() {
    let labels = [
        text("Program", 125.0, 540.0).size(18.0),
        text("Input", 130.0, 489.0).size(18.0),
    ];
    let parts = [shown(&[prose(700.0)]), peak(), shown(&labels)];
    let pdf = outlined(&parts, "Chapter 1 Statements");

    let blocks = book(&pdf);

    assert_eq!(outline(&blocks), [PROSE, "image/png"]);
    assert_eq!(alts(&blocks), ["Program\nInput"]);
}

#[test]
fn book_keeps_a_title_of_the_outline_out_of_a_drawing() {
    let title = text("Statements", 120.0, 540.0).size(18.0);
    let parts = [shown(&[prose(700.0)]), peak(), shown(&[title])];
    let pdf = outlined(&parts, "Chapter 1 Statements");

    assert_eq!(outline(&book(&pdf)), [PROSE, &heading("Statements")]);
}

#[test]
fn book_keeps_prose_with_a_drawn_formula_in_it_as_text() {
    // Indented, so it may be taken for a label; the formula starts over its
    // end.
    let words = [
        text("Aos dez dias do mes", 76.0, 650.0),
        text("reuniu-se a assembleia", 230.0, 650.0),
    ];
    let formula = drawn("180 645 m 195 670 l S 195 670 m 220 645 l S");
    let pdf = page_of(&[shown(&[prose(700.0)]), formula, shown(&words)]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_wide_text_off_the_margin_out_of_a_drawing() {
    // The drawing runs over the start of the line.
    let line = text("reuniu-se a assembleia geral da associacao", 150.0, 540.0);
    let pdf = page_of(&[shown(&[prose(700.0)]), peak(), shown(&[line])]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_a_grid_of_boxes_as_an_image() {
    let frame = "100 500 72 72 re S";
    let cells = "110 550 14 14 re f 140 550 14 14 re f 110 520 14 14 re f";
    let pdf = page_of(&[shown(&[prose(700.0)]), drawn(frame), drawn(cells)]);

    assert_eq!(outline(&book(&pdf)), [PROSE, "image/png"]);
}

#[test]
fn book_leaves_out_a_drawing_with_prose_at_its_height() {
    // The drawing is past the end of the line, which it does not cut.
    let beside = drawn("420 500 m 470 600 l S 470 600 m 520 500 l S");
    let pdf = page_of(&[shown(&[prose(700.0), prose(540.0)]), beside]);

    assert_eq!(outline(&book(&pdf)), [PROSE, PROSE]);
}

#[test]
fn book_leaves_out_a_drawing_the_size_of_an_icon() {
    let tiny = drawn("100 500 m 110 515 l S 110 515 m 120 500 l S");
    let pdf = page_of(&[shown(&[prose(700.0)]), tiny]);

    assert_eq!(outline(&book(&pdf)), [PROSE]);
}

#[test]
fn book_keeps_a_raster_image_over_a_rule_as_it_is() {
    let mut writer = Writer::default();
    let dict = "/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8";
    let image = writer.stream(dict, &[0, 85, 170, 255]);
    let parts = [
        shown(&[prose(700.0)]),
        drawn("q 200 0 0 100 100 500 cm /Im1 Do Q"),
        drawn("100 498 m 300 498 l S"),
    ];
    let resources = format!("/XObject << /Im1 {image} 0 R >>");
    writer.document(&[parts.concat()], &resources, "<< >>");
    let pdf = writer.finish();

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_boxes_of_code_as_text() {
    let boxes = drawn("170 540 60 30 re S 100 500 60 30 re S 240 500 60 30 re S");
    let code = [
        text("Start", 185.0, 550.0).mono(),
        text("Read", 115.0, 510.0).mono(),
        text("Write", 255.0, 510.0).mono(),
    ];
    // Enough prose that the monospaced font is not the font of the text.
    let around = shown(&[prose(700.0), prose(400.0)]);
    let pdf = page_of(&[around, boxes, shown(&code)]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_a_region_full_of_text_as_text() {
    // A peak of 40 points with 15 letters in it.
    let words = [
        text("Loads", 105.0, 503.0),
        text("Saved", 105.0, 515.0),
        text("Sends", 105.0, 527.0),
    ];
    let pdf = page_of(&[shown(&[prose(700.0)]), icon(), shown(&words)]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_leaves_out_boxes_that_each_cover_the_whole_region() {
    let boxes = drawn("100 500 72 72 re S 101 501 70 70 re S 102 502 69 69 re S");
    let pdf = page_of(&[shown(&[prose(700.0)]), boxes]);

    assert_eq!(outline(&book(&pdf)), [PROSE]);
}

#[test]
fn book_keeps_framed_notes_as_text() {
    let frames = drawn("80 580 320 50 re S 80 525 200 50 re S 80 470 200 50 re S");
    let notes = [600.0, 545.0, 490.0].map(|y| text("Note", 100.0, y));
    let pdf = page_of(&[shown(&[prose(700.0)]), frames, shown(&notes)]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_the_backgrounds_behind_short_lines_as_text() {
    let grounds = drawn("0.9 g 100 656 40 14 re f 130 640 40 14 re f 160 624 40 14 re f 0 g");
    let lines = [(90.0, 660.0), (120.0, 644.0), (150.0, 628.0)];
    let words = lines.map(|(x, y)| text("Set the value", x, y));
    let pdf = page_of(&[shown(&[prose(700.0)]), grounds, shown(&words)]);

    assert_eq!(book(&pdf), read(&pdf));
}
