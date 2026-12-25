use super::test_drawing::*;
use crate::readers::pdf::test_pdf::text;
use crate::readers::pdf::{ReadError, read_pdf_book};

#[test]
fn book_keeps_a_captioned_drawing_as_an_image() {
    let caption = text(CAPTION, 72.0, 470.0);
    let pdf = page_of(&[shown(&[prose(700.0)]), roof(), shown(&[caption])]);

    assert_eq!(outline(&book(&pdf)), [PROSE, "image/png", CAPTION]);
}

#[test]
fn book_puts_the_labels_of_a_drawing_in_its_alternative_text() {
    let blocks = book(&labelled());

    assert_eq!(outline(&blocks), [PROSE, "image/png", CAPTION]);
    assert_eq!(alts(&blocks), ["Load\nSave Run\nStore"]);
}

#[test]
fn book_draws_only_the_region_of_the_figure() {
    let caption = text(CAPTION, 72.0, 470.0);
    let pdf = page_of(&[shown(&[prose(700.0)]), roof(), shown(&[caption])]);

    let (width, height, pixels) = only_png(&book(&pdf));

    // 100 pt and 2 pt on each side, at 200 dpi.
    assert_eq!((width, height), (289, 289));
    assert!(pixels.iter().any(|&sample| sample < 64), "nothing is drawn");
}

#[test]
fn book_puts_a_drawing_below_its_caption_after_it() {
    let caption = text(CAPTION, 72.0, 650.0);
    let parts = [
        shown(&[prose(700.0), caption]),
        roof(),
        shown(&[prose(300.0)]),
    ];
    let pdf = page_of(&parts);

    assert_eq!(outline(&book(&pdf)), [PROSE, CAPTION, "image/png", PROSE]);
}

#[test]
fn book_keeps_a_framed_listing_with_a_caption_as_text() {
    let code = [
        text("let total = count + 1;", 100.0, 520.0).mono(),
        text("println!(\"{total}\");", 100.0, 500.0).mono(),
    ];
    let caption = text(CAPTION, 72.0, 460.0);
    let parts = [
        shown(&[prose(700.0)]),
        drawn("90 480 250 60 re S"),
        shown(&code),
        shown(&[caption]),
    ];
    let pdf = page_of(&parts);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_text_between_rules_as_text() {
    let rules = drawn("72 640 m 300 640 l S 72 600 m 300 600 l S");
    let caption = text(CAPTION, 72.0, 615.0);
    let pdf = page_of(&[
        shown(&[prose(700.0), caption]),
        rules,
        shown(&[prose(300.0)]),
    ]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_does_not_take_an_underline_for_a_drawing() {
    // The drawing is below the caption: the underline above it is none.
    let link = text("folio.example/a-very-long-address", 72.0, 670.0);
    let line = drawn("72 668 150 0.5 re f");
    let caption = text(CAPTION, 72.0, 640.0);
    let parts = [shown(&[prose(700.0), link, caption]), line, roof()];
    let pdf = page_of(&[parts.concat(), shown(&[prose(300.0)])]);

    let address = "folio.example/a-very-long-address";
    let expected = [PROSE, address, CAPTION, "image/png", PROSE];
    assert_eq!(outline(&book(&pdf)), expected);
}

#[test]
fn book_does_not_take_a_sentence_about_a_figure_for_a_caption() {
    let mention = text(
        "Figure 1.1 shows the way the minutes are approved here.",
        72.0,
        660.0,
    );
    let caption = text(CAPTION, 72.0, 470.0);
    let pdf = page_of(&[shown(&[prose(700.0), mention]), roof(), shown(&[caption])]);

    let sentence = "Figure 1.1 shows the way the minutes are approved here.";
    assert_eq!(
        outline(&book(&pdf)),
        [PROSE, sentence, "image/png", CAPTION]
    );
}

#[test]
fn book_keeps_a_captioned_raster_image_as_it_is() {
    let pdf = captioned_picture();

    let blocks = book(&pdf);

    assert_eq!(outline(&blocks), [PROSE, "image/png", CAPTION]);
    assert_eq!(blocks, read(&pdf));
}

#[test]
fn book_keeps_the_prose_a_drawing_crosses() {
    // The stroke starts under the caption and runs through the next line.
    let line = drawn("100 645 m 150 500 l S");
    let caption = text(CAPTION, 72.0, 650.0);
    let parts = [shown(&[prose(700.0), caption, prose(630.0)]), line];
    let pdf = page_of(&parts);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_ignores_what_is_drawn_in_white() {
    let white = drawn("1 G 100 500 m 150 600 l 200 500 l S 0 G");
    let caption = text(CAPTION, 72.0, 470.0);
    let pdf = page_of(&[shown(&[prose(700.0)]), white, shown(&[caption])]);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_clips_a_drawing_to_what_the_page_shows() {
    let huge = drawn("q 100 500 100 100 re W n 0 0 m 500 800 l S Q");
    let caption = text(CAPTION, 72.0, 470.0);
    let pdf = page_of(&[shown(&[prose(700.0)]), huge, shown(&[caption])]);

    let (width, height, _) = only_png(&book(&pdf));

    // The 100 pt of the clip and 2 pt on each side, at 200 dpi.
    assert_eq!((width, height), (289, 289));
}

#[test]
fn book_stops_when_cancelled_while_drawing_figures() {
    let mut asked = Vec::new();
    // Once the only page is read, the next question is about drawing it.
    let mut cancel_drawing = |read, total| {
        asked.push((read, total));
        asked.len() < 2
    };

    let result = read_pdf_book(&labelled(), None, &mut cancel_drawing);

    assert_eq!(result.map(|book| book.model), Err(ReadError::Cancelled));
    assert_eq!(asked, [(1, 1), (1, 1)]);
}

#[test]
fn read_pdf_still_leaves_drawings_out() {
    let blocks = read(&labelled());

    assert_eq!(alts(&blocks), Vec::<String>::new());
    let text = outline(&blocks).join(" ");
    assert!(text.contains("Load Save Run Store"), "{text}");
}

#[test]
fn book_knows_a_caption_in_capitals() {
    let pdf = roofed("FIGURE 1.1: the flow");

    let expected = [PROSE, "image/png", "FIGURE 1.1: the flow"];
    assert_eq!(outline(&book(&pdf)), expected);
}

#[test]
fn book_knows_a_caption_that_opens_with_an_accented_capital() {
    let pdf = roofed("Figura 3 Índice");

    let expected = [PROSE, "image/png", "Figura 3 Índice"];
    assert_eq!(outline(&book(&pdf)), expected);
}

#[test]
fn book_does_not_take_a_line_that_goes_on_a_paragraph_for_a_caption() {
    let line = text("Figure 1.1. All of this goes on.", 72.0, 686.0);
    let parts = [shown(&[prose(700.0), line]), roof(), shown(&[prose(300.0)])];
    let pdf = page_of(&parts);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_keeps_the_lines_of_a_caption_together() {
    let first = text("Figure 1.1: the flow of the", 72.0, 650.0);
    let parts = [
        shown(&[prose(700.0), first, text("minutes", 72.0, 636.0)]),
        drawn("100 560 m 150 628 l 200 560 l S"),
    ];
    let pdf = page_of(&parts);

    let caption = "Figure 1.1: the flow of the minutes";
    assert_eq!(outline(&book(&pdf)), [PROSE, caption, "image/png"]);
}

#[test]
fn book_keeps_prose_with_code_in_it_out_of_a_figure() {
    let line = [
        text("Aos dez dias do mes de", 72.0, 640.0),
        text("count", 214.0, 640.0).mono(),
        text("reuniu-se a assembleia geral.", 256.0, 640.0),
    ];
    let pdf = page_of(&[
        shown(&[prose(700.0)]),
        drawn("100 660 m 150 680 l S"),
        shown(&line),
        roof(),
        shown(&[text(CAPTION, 72.0, 470.0)]),
    ]);

    let blocks = book(&pdf);

    assert_eq!(blocks[..2], read(&pdf)[..2]);
    assert_eq!(outline(&blocks[2..]), ["image/png", CAPTION]);
}

#[test]
fn book_keeps_the_last_line_of_a_paragraph_out_of_a_figure() {
    let last = text("da assembleia geral dos socios.", 72.0, 686.0);
    let pdf = page_of(&[
        shown(&[prose(700.0), last]),
        drawn("100 580 m 150 678 l 200 580 l S"),
        shown(&[text(CAPTION, 72.0, 470.0)]),
    ]);

    let paragraph = format!("{PROSE} da assembleia geral dos socios.");
    let expected = [paragraph.as_str(), "image/png", CAPTION];
    assert_eq!(outline(&book(&pdf)), expected);
}

#[test]
fn book_keeps_a_wide_row_of_numbers_in_its_figure() {
    let numbers = "10 20 30 40 50 60 70 80 90 100 110 120 130 140 150 160 170 180";
    let pdf = page_of(&[
        shown(&[prose(700.0)]),
        roof(),
        shown(&[text(numbers, 72.0, 520.0), text(CAPTION, 72.0, 450.0)]),
    ]);

    let blocks = book(&pdf);

    assert_eq!(outline(&blocks), [PROSE, "image/png", CAPTION]);
    assert_eq!(alts(&blocks), [numbers]);
}

#[test]
fn book_keeps_a_listing_above_a_drawing_as_text() {
    let pdf = page_of(&[
        shown(&[prose(700.0)]),
        drawn("90 650 250 30 re S"),
        shown(&[text("let total = count + 1;", 100.0, 660.0).mono()]),
        roof(),
        shown(&[text(CAPTION, 72.0, 470.0)]),
    ]);

    let blocks = book(&pdf);

    assert_eq!(blocks[..2], read(&pdf)[..2]);
    assert_eq!(outline(&blocks[2..]), ["image/png", CAPTION]);
}

#[test]
fn book_keeps_the_ends_of_a_long_rule_as_they_are() {
    let rule = drawn("72 600 m 420 600 l S 72 599 m 72 601 l S 420 599 m 420 601 l S");
    let parts = [
        shown(&[prose(700.0)]),
        rule,
        shown(&[text(CAPTION, 72.0, 470.0)]),
    ];
    let pdf = page_of(&parts);

    assert_eq!(book(&pdf), read(&pdf));
}

#[test]
fn book_draws_figures_that_meet_as_one() {
    // The label is level with the second caption: only the first takes it.
    let drawings = drawn("200 488 m 225 590 l 250 488 l S 245 488 m 260 560 l 310 520 l S");
    let texts = [
        text("Figure 1.1: left", 72.0, 480.0),
        text("Load", 210.0, 470.0),
        text("Figure 1.2: right", 400.0, 470.0),
    ];
    let pdf = page_of(&[shown(&[prose(700.0)]), drawings, shown(&texts)]);

    let blocks = book(&pdf);

    // From 200 pt to 310 pt and 2 pt on each side, at 200 dpi.
    assert_eq!(only_png(&blocks).0, 317);
    assert_eq!(alts(&blocks), ["Load"]);
}

#[test]
fn book_draws_the_figure_beside_a_caption_in_the_margin() {
    // The drawing reaches below the caption, which is left of the column.
    let drawing = drawn("100 600 m 150 660 l 200 600 l S");
    let caption = text("Figure 1.1", 4.0, 630.0);
    let parts = [
        shown(&[prose(700.0), caption]),
        drawing,
        shown(&[prose(560.0)]),
    ];
    let pdf = page_of(&parts);

    let expected = [PROSE, "image/png", "Figure 1.1", PROSE];
    assert_eq!(outline(&book(&pdf)), expected);
}

#[test]
fn book_draws_the_raster_images_of_a_figure_in_it() {
    let blocks = book(&crossed_picture());

    assert_eq!(outline(&blocks), [PROSE, "image/png", CAPTION]);
    // The 200 pt of the image and 2 pt on each side, at 200 dpi.
    assert_eq!(only_png(&blocks).0, 567);
}

#[test]
fn book_ignores_what_covers_the_page() {
    let background = drawn("5 60 m 590 837 l S");
    let pdf = page_of(&[background, shown(&[text(CAPTION, 72.0, 40.0)])]);

    assert_eq!(book(&pdf), read(&pdf));
}
