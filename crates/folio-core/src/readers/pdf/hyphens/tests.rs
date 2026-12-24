use crate::model::{Block, Inline};
use crate::readers::pdf::test_pdf::{Text, Writer, content, pdf, text};
use crate::readers::pdf::{read_pdf, read_pdf_book};

/// One page with a line per item; an empty one ends the paragraph.
fn page(lines: &[&str]) -> Vec<Text> {
    let mut y = 760.0;
    let mut page = Vec::new();
    for line in lines {
        if line.is_empty() {
            y -= 30.0;
            continue;
        }
        y -= 14.0;
        page.push(text(line, 72.0, y));
    }
    page
}

fn book_of(bytes: &[u8]) -> Vec<Block> {
    let book = read_pdf_book(bytes, None, &mut |_, _| true).unwrap();
    book.model.blocks
}

fn book(lines: &[&str]) -> Vec<Block> {
    book_of(&pdf(&[page(lines)]))
}

fn para(text: &str) -> Block {
    Block::Paragraph(vec![Inline::Text(text.to_string())])
}

#[test]
fn book_joins_a_word_cut_at_the_end_of_a_line() {
    let blocks = book(&["We saw something", "", "and then some-", "thing else"]);

    assert_eq!(blocks[1], para("and then something else"));
}

#[test]
fn book_keeps_the_hyphen_of_a_compound_word() {
    let blocks = book(&[
        "A well-known and well-known wellknown case",
        "",
        "it is well-",
        "known here",
    ]);

    assert_eq!(blocks[1], para("it is well-known here"));
}

/// A page whose text is in a form XObject, in Helvetica with the `fi`
/// ligature at code 1, written `~` in `lines`.
fn book_with_ligature(lines: &[&str]) -> Vec<Block> {
    let mut writer = Writer::default();
    let font = writer.add(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding \
         << /BaseEncoding /WinAnsiEncoding /Differences [1 /fi] >> >>",
    );
    let texts = page(lines);
    let stream = String::from_utf8(content(&texts))
        .unwrap()
        .replace('~', "\\001");
    let form = writer.stream(
        &format!(
            "/Type /XObject /Subtype /Form /BBox [0 0 612 792] \
             /Resources << /Font << /F1 {font} 0 R >> >>"
        ),
        stream.as_bytes(),
    );
    let resources = format!("/XObject << /X1 {form} 0 R >>");
    writer.document(&[b"/X1 Do".to_vec()], &resources, "<< >>");
    book_of(&writer.finish())
}

#[test]
fn book_joins_a_word_written_whole_with_a_ligature() {
    let blocks = book_with_ligature(&["It was ~nally done", "", "and it was fi-", "nally over"]);

    assert_eq!(blocks[1], para("and it was finally over"));
}

#[test]
fn book_keeps_the_hyphen_before_a_capital_or_a_digit() {
    let blocks = book(&[
        "An antiAmerican vitaminb crowd",
        "",
        "very anti-",
        "American and vitamin-",
        "12 too",
    ]);

    assert_eq!(blocks[1], para("very anti-American and vitamin-12 too"));
}

#[test]
fn book_that_does_not_hyphenate_keeps_an_unknown_hyphen() {
    let blocks = book(&["We read a self-", "made rule here"]);

    assert_eq!(blocks, [para("We read a self-made rule here")]);
}

#[test]
fn book_that_hyphenates_joins_an_unknown_word() {
    let blocks = book(&[
        "We saw something",
        "",
        "and then some-",
        "thing else",
        "",
        "it is un-",
        "believable",
    ]);

    assert_eq!(blocks[2], para("it is unbelievable"));
}

/// Lines that show the book cuts words.
const HYPHENATES: [&str; 4] = ["We saw something", "", "and then some-", "thing else"];

/// A book that cuts words, with `lines` as its last paragraphs.
fn hyphenating(lines: &[&str]) -> Vec<Block> {
    let all = [&HYPHENATES[..], &[""], lines].concat();
    book(&all)
}

#[test]
fn book_keeps_the_hyphen_between_two_words_it_uses() {
    let blocks = hyphenating(&[
        "The dog saw a house and the dog left the house",
        "",
        "a dog-",
        "house",
    ]);

    assert_eq!(blocks[3], para("a dog-house"));
}

#[test]
fn book_keeps_the_last_hyphen_of_a_longer_compound() {
    let blocks = hyphenating(&["we divide-and-", "conquer it"]);

    assert_eq!(blocks[2], para("we divide-and-conquer it"));
}

#[test]
fn parts_of_cut_words_are_not_words_of_the_book() {
    // Counted, "walk" and "ing" would each be a word the book writes twice.
    let blocks = hyphenating(&["we saw them walk-", "ing and they walk-", "ing again"]);

    assert_eq!(
        blocks[2],
        para("we saw them walking and they walking again")
    );
}

#[test]
fn book_joins_a_word_cut_inside_bold_text() {
    let mut lines = page(&HYPHENATES);
    lines.extend([
        text("and it ", 72.0, 600.0),
        text("was some-", 106.0, 600.0).bold(),
        text("thing", 72.0, 586.0).bold(),
        text(" else", 101.0, 586.0),
    ]);

    let blocks = book_of(&pdf(&[lines]));

    let bold = Inline::Bold(vec![Inline::Text("was something".to_string())]);
    let plain = |text: &str| Inline::Text(text.to_string());
    let expected = Block::Paragraph(vec![plain("and it "), bold, plain(" else")]);
    assert_eq!(blocks[2], expected);
}

#[test]
fn book_joins_a_word_cut_in_a_list_item_and_in_a_heading() {
    let mut lines = page(&HYPHENATES);
    lines.extend([
        text("A very long some-", 72.0, 640.0).size(20.0),
        text("thing title", 72.0, 618.0).size(20.0),
        text("- an item with some-", 72.0, 570.0),
        text("thing in it", 82.0, 556.0),
    ]);

    let blocks = book_of(&pdf(&[lines]));

    let shown = format!("{:?}", &blocks[2..]);
    assert!(
        shown.contains(r#"Text("A very long something title")"#),
        "{shown}"
    );
    assert!(
        shown.contains(r#"Text("an item with something in it")"#),
        "{shown}"
    );
}

#[test]
fn book_keeps_hyphens_in_code() {
    let mut lines = page(&HYPHENATES);
    lines.extend([
        text("cat some-", 72.0, 640.0).mono(),
        text("thing", 72.0, 626.0).mono(),
        text("then run ", 72.0, 570.0),
        text("some-", 122.0, 570.0).mono(),
        text("thing", 72.0, 556.0).mono(),
        text(" now", 108.0, 556.0),
    ]);

    let blocks = book_of(&pdf(&[lines]));

    let shown = format!("{:?}", &blocks[2..]);
    assert!(shown.contains(r"cat some-\nthing"), "{shown}");
    assert!(shown.contains(r#"Code("some-thing")"#), "{shown}");
}

#[test]
fn book_shows_a_drawn_soft_hyphen() {
    let blocks = book(&["Run Command\u{ad}Line and some\u{ad}", "Tools here"]);

    assert_eq!(blocks, [para("Run Command-Line and some-Tools here")]);
}

#[test]
fn book_joins_an_address_cut_at_the_end_of_a_line() {
    let blocks = hyphenating(&[
        "see https://example.com/some-",
        "thing/else and www.example.",
        "com/page and https:",
        "//example.org today",
    ]);

    let expected = "see https://example.com/some-thing/else \
                    and www.example.com/page and https://example.org today";
    assert_eq!(blocks[2], para(expected));
}

#[test]
fn book_keeps_the_space_after_a_whole_address() {
    let blocks = book(&[
        "read https://example.com/.",
        "Then go to www.example.org.",
        "today",
    ]);

    let expected = "read https://example.com/. Then go to www.example.org. today";
    assert_eq!(blocks, [para(expected)]);
}

#[test]
fn read_pdf_keeps_the_hyphen_at_the_end_of_a_line() {
    let lines = [
        "some thing something",
        "some\u{ad}",
        "thing and some-",
        "thing",
    ];
    let bytes = pdf(&[page(&lines)]);

    let blocks = read_pdf(&bytes, None).unwrap().blocks;

    let expected = "some thing something some\u{ad} thing and some-thing";
    assert_eq!(blocks, [para(expected)]);
}

#[test]
fn book_keeps_a_dash_at_the_end_of_a_line() {
    // "bar" and "word-next" are written elsewhere: read as cut words, the
    // dashes would lose a hyphen.
    let blocks = book(&[
        "the word-next by the bar",
        "",
        "a pause -",
        "bar then word--",
        "next here",
    ]);

    assert_eq!(blocks[1], para("a pause -bar then word--next here"));
}

#[test]
fn words_in_code_are_not_words_of_the_book() {
    let mut lines = vec![text("selfmade", 72.0, 700.0).mono()];
    lines.extend([text("a self-", 72.0, 640.0), text("made rule", 72.0, 626.0)]);

    let blocks = book_of(&pdf(&[lines]));

    assert_eq!(blocks[1], para("a self-made rule"));
}
