use crate::model::{Block, Inline};
use crate::readers::pdf::test_pdf::{Text, Writer, content, pdf, pdf_with_info, text};
use crate::readers::pdf::{read_pdf, read_pdf_book};

const BODY: [&str; 6] = ["Alfa.", "Beta.", "Gama.", "Delta.", "Zeta.", "Teta."];

fn blocks(pages: &[Vec<Text>]) -> Vec<Block> {
    let book = read_pdf_book(&pdf(pages), None, &mut |_, _| true).unwrap();
    book.model.blocks
}

/// The paragraphs of the book, in order, without its page breaks.
fn paragraphs(pages: &[Vec<Text>]) -> Vec<String> {
    texts_of(blocks(pages))
}

fn texts_of(blocks: Vec<Block>) -> Vec<String> {
    let blocks = blocks.into_iter();
    blocks
        .filter(|block| *block != Block::PageBreak)
        .map(|block| match block {
            Block::Paragraph(inlines)
            | Block::Heading {
                content: inlines, ..
            } => plain(&inlines),
            Block::Code { text, .. } => text,
            other => panic!("unexpected {other:?}"),
        })
        .collect()
}

fn plain(inlines: &[Inline]) -> String {
    let texts = inlines.iter().map(|inline| match inline {
        Inline::Text(text) | Inline::Code(text) => text.clone(),
        other => panic!("unexpected {other:?}"),
    });
    texts.collect()
}

/// `count` pages of one body line each, with the lines `edge` puts around it.
fn pages(count: usize, edge: impl Fn(usize) -> Vec<Text>) -> Vec<Vec<Text>> {
    let page = |index: usize| {
        let mut lines = vec![text(BODY[index % BODY.len()], 72.0, 500.0)];
        lines.extend(edge(index));
        lines
    };
    (0..count).map(page).collect()
}

fn head(line: &str) -> Text {
    text(line, 72.0, 750.0)
}

fn foot(line: &str) -> Text {
    text(line, 72.0, 40.0)
}

#[test]
fn book_leaves_out_lines_with_the_label_of_their_page() {
    let pages = pages(3, |index| vec![foot(&(index + 1).to_string())]);

    assert_eq!(paragraphs(&pages), ["Alfa.", "Beta.", "Gama."]);
}

#[test]
fn book_keeps_a_number_that_is_not_the_label_of_its_page() {
    // Too far apart to be a text repeated on pages in a row.
    let pages = pages(7, |index| match index {
        0 => vec![foot("40")],
        3 => vec![foot("17")],
        6 => vec![foot("88")],
        _ => Vec::new(),
    });

    let found = paragraphs(&pages);

    let numbers = found.iter().filter(|t| t.parse::<u32>().is_ok());
    assert_eq!(numbers.collect::<Vec<_>>(), ["40", "17", "88"]);
}

/// A book of the pages, with an outline of one entry per (title, page).
fn outlined(pages: &[Vec<Text>], entries: &[(&str, usize)]) -> Vec<u8> {
    let contents: Vec<Vec<u8>> = pages.iter().map(|texts| content(texts)).collect();
    let mut writer = Writer::default();
    writer.document(&contents, "", "<< >>");
    add_outline(&mut writer, entries);
    writer.finish()
}

/// Adds the outline to the catalog of `writer`, after its document.
fn add_outline(writer: &mut Writer, entries: &[(&str, usize)]) {
    let tree = String::from_utf8(writer.objects[1].clone()).unwrap();
    let kids = tree.split(['[', ']']).nth(1).unwrap();
    let refs: Vec<&str> = kids.split(" 0 R").map(str::trim).collect();
    let root = writer.objects.len() + 1;
    writer.add(format!("<< /Type /Outlines /First {} 0 R >>", root + 1));
    for (index, (title, page)) in entries.iter().enumerate() {
        let next = (index + 1 < entries.len()).then(|| format!("/Next {} 0 R", root + index + 2));
        let destination = format!("/Dest [{} 0 R /Fit]", refs[*page]);
        let next = next.unwrap_or_default();
        writer.add(format!("<< /Title ({title}) {destination} {next} >>"));
    }
    let catalog = format!("<< /Type /Catalog /Pages 2 0 R /Outlines {root} 0 R >>");
    writer.objects[0] = catalog.into_bytes();
}

#[test]
fn book_leaves_out_the_running_title_of_a_section() {
    let pages = pages(10, |index| match index {
        0 => vec![head("Naming")],
        3 | 6 | 9 => vec![head("2.1 Naming")],
        _ => Vec::new(),
    });
    let bytes = outlined(&pages, &[("Naming", 0)]);

    let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();

    assert_eq!(book.outline[0].page, Some(0));
    let texts = texts_of(book.model.blocks);
    assert_eq!(
        texts
            .iter()
            .filter(|t| t.contains("Naming"))
            .collect::<Vec<_>>(),
        ["Naming"]
    );
}

#[test]
fn book_keeps_the_title_its_outline_entry_points_to() {
    let pages = pages(13, |index| match index {
        3 | 6 | 9 | 12 => vec![head("Naming")],
        _ => Vec::new(),
    });
    let bytes = outlined(&pages, &[("Naming", 0), ("Naming", 12)]);

    let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();

    let texts = texts_of(book.model.blocks);
    assert_eq!(texts[texts.len() - 2..], ["Alfa.", "Naming"]);
    assert_eq!(texts.iter().filter(|t| *t == "Naming").count(), 1);
}

#[test]
fn book_leaves_out_the_same_text_on_pages_in_a_row() {
    let pages = pages(5, |index| match index {
        0 | 2 | 4 => vec![head(&format!("Rev {index} Handbook"))],
        _ => Vec::new(),
    });
    let bytes = pdf_with_info(&pages, "/Title (Handbook)");

    let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();

    let texts = texts_of(book.model.blocks);
    assert_eq!(texts, ["Alfa.", "Beta.", "Gama.", "Delta.", "Zeta."]);
}

#[test]
fn book_keeps_a_title_repeated_far_apart() {
    let pages = pages(7, |index| match index {
        0 | 3 | 6 => vec![head("Exercises")],
        _ => Vec::new(),
    });

    let found = paragraphs(&pages);

    assert_eq!(found.iter().filter(|t| *t == "Exercises").count(), 3);
}

#[test]
fn book_keeps_code_repeated_at_the_edge_of_pages() {
    // Enough prose that the monospaced font is not the font of the document.
    let prose = "A rotina soma os valores de cada parcela e guarda o total.";
    let pages = pages(3, |_| {
        let code = text("return total;", 72.0, 40.0).mono();
        vec![text(prose, 72.0, 600.0), code]
    });

    let found = paragraphs(&pages);

    assert_eq!(found.iter().filter(|t| *t == "return total;").count(), 3);
}

#[test]
fn book_keeps_printed_contents_lines() {
    // Nor is a line of symbols alone ever a running head.
    let pages = pages(3, |index| {
        let entry = head(&format!("Naming . . . . . {index}"));
        vec![entry, foot("}")]
    });

    let found = paragraphs(&pages);

    assert_eq!(found.iter().filter(|t| t.starts_with("Naming")).count(), 3);
    assert_eq!(found.iter().filter(|t| *t == "}").count(), 3);
}

#[test]
fn running_text_that_is_no_title_stays_once() {
    let pages = pages(4, |index| {
        let number = index + 1;
        vec![foot(&format!("Draft of the board {number}"))]
    });

    let found = paragraphs(&pages);

    let expected = ["Alfa.", "Draft of the board", "Beta.", "Gama.", "Delta."];
    assert_eq!(found, expected);
}

#[test]
fn book_labels_its_pages_by_the_printed_numbers() {
    // Two pages before the one printed as 1.
    let pages = pages(6, |index| match index {
        0 | 1 => Vec::new(),
        _ => vec![foot(&(index - 1).to_string())],
    });

    let book = read_pdf_book(&pdf(&pages), None, &mut |_, _| true).unwrap();

    assert_eq!(book.labels, ["1", "2", "1", "2", "3", "4"]);
    assert_eq!(texts_of(book.model.blocks), BODY);
}

#[test]
fn book_with_scattered_numbers_keeps_the_positions() {
    let numbers = ["7", "2", "30", "1", "90", "12"];
    let pages = pages(6, |index| vec![foot(numbers[index])]);

    let book = read_pdf_book(&pdf(&pages), None, &mut |_, _| true).unwrap();

    assert_eq!(book.labels, ["1", "2", "3", "4", "5", "6"]);
}

/// Three pages of "Antes", an image and a line, under a running head.
fn pictured() -> Vec<u8> {
    let mut writer = Writer::default();
    let dict = "/Type /XObject /Subtype /Image /Width 2 /Height 2 \
                /ColorSpace /DeviceGray /BitsPerComponent 8";
    let image = writer.stream(dict, &[0, 255, 255, 0]);
    let resources = format!("/XObject << /Im1 {image} 0 R >>");
    let page = |number: usize| {
        let head = head(&format!("Manual de uso {number}"));
        let mut drawn = content(&[head, text("Antes", 72.0, 700.0)]);
        drawn.extend(b"q 100 0 0 100 100 400 cm /Im1 Do Q\n");
        drawn.extend(content(&[text(BODY[number], 72.0, 200.0)]));
        drawn
    };
    let contents: Vec<Vec<u8>> = (1..=3).map(page).collect();
    writer.document(&contents, &resources, "<< /Title (Manual de uso) >>");
    writer.finish()
}

#[test]
fn image_stays_in_place_when_the_running_head_goes() {
    let book = read_pdf_book(&pictured(), None, &mut |_, _| true).unwrap();

    let kinds: Vec<&str> = book.model.blocks.iter().map(kind).collect();
    let page = ["text", "image", "text"];
    let expected = [&page[..], &["break"], &page, &["break"], &page].concat();
    assert_eq!(kinds, expected);
}

fn kind(block: &Block) -> &'static str {
    match block {
        Block::Image { .. } => "image",
        Block::PageBreak => "break",
        _ => "text",
    }
}

#[test]
fn paragraphs_around_a_page_break_are_next_to_it() {
    let pages = pages(3, |index| {
        vec![head("Manual"), foot(&(index + 1).to_string())]
    });
    let bytes = pdf_with_info(&pages, "/Title (Manual)");

    let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();

    let para = |line: &str| Block::Paragraph(vec![Inline::Text(line.to_string())]);
    let expected = [
        para("Alfa."),
        Block::PageBreak,
        para("Beta."),
        Block::PageBreak,
        para("Gama."),
    ];
    assert_eq!(book.model.blocks, expected);
}

#[test]
fn read_pdf_keeps_running_heads() {
    let pages = pages(3, |index| {
        vec![head("Manual"), foot(&(index + 1).to_string())]
    });

    let model = read_pdf(&pdf(&pages), None).unwrap();

    let texts = texts_of(model.blocks);
    assert_eq!(texts[..3], ["Alfa.", "Manual", "1"]);
    assert_eq!(texts.len(), 9);
}

#[test]
fn short_document_keeps_its_first_and_last_lines() {
    let pages = pages(2, |index| {
        vec![head("Manual"), foot(&(index + 1).to_string())]
    });

    let found = paragraphs(&pages);

    assert_eq!(found, ["Alfa.", "Manual", "1", "Beta.", "Manual", "2"]);
}

#[test]
fn label_is_cut_only_at_the_ends_of_a_row() {
    // Drawn apart, "Table 5" and the number at its right are two lines.
    let pages = pages(3, |index| {
        let number = (index + 1).to_string();
        let table = head(&format!("Table {number}"));
        let between = text(BODY[index + 3], 72.0, 300.0);
        vec![table, between, text(&number, 300.0, 750.0)]
    });

    let found = paragraphs(&pages);

    let expected = [
        "Alfa.", "Table 1", "Delta.", "Beta.", "Zeta.", "Gama.", "Teta.",
    ];
    assert_eq!(found, expected);
}

/// What is left of three pages with `line` at their foot, numbered, in a
/// book whose outline has one entry titled `title`.
fn footed(title: &str, line: &str) -> Vec<String> {
    let pages = pages(3, |index| vec![foot(&format!("{line} {}", index + 1))]);
    let bytes = outlined(&pages, &[(title, 0)]);
    let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();
    texts_of(book.model.blocks)
}

#[test]
fn running_text_ending_in_part_of_a_title_word_stays_once() {
    let found = footed("Art", "Notes on the Cart");

    assert_eq!(found, ["Alfa.", "Notes on the Cart", "Beta.", "Gama."]);
}

#[test]
fn running_text_ending_in_a_one_letter_title_stays_once() {
    let found = footed("A", "Notes on plan A");

    assert_eq!(found, ["Alfa.", "Notes on plan A", "Beta.", "Gama."]);
}

#[test]
fn numbers_beyond_the_position_count_as_numbered_rows() {
    let numbers = ["900", "800", "1", "2", "3", "700", "600"];
    let pages = pages(7, |index| vec![foot(numbers[index])]);

    let book = read_pdf_book(&pdf(&pages), None, &mut |_, _| true).unwrap();

    assert_eq!(book.labels, ["1", "2", "3", "4", "5", "6", "7"]);
}

#[test]
fn book_that_starts_at_a_later_page_is_labelled_by_its_numbers() {
    let pages = pages(4, |index| vec![foot(&(index + 40).to_string())]);

    let book = read_pdf_book(&pdf(&pages), None, &mut |_, _| true).unwrap();

    assert_eq!(book.labels, ["40", "41", "42", "43"]);
}
