use uuid::Uuid;

use super::super::book::{Facts, book_of_pdf};
use crate::model::{Block, DocumentModel, Inline};
use crate::readers::OutlineEntry;
use crate::writers::{Book, Contents};

fn words(text: &str) -> Vec<Inline> {
    vec![Inline::Text(text.to_string())]
}

fn para(text: &str) -> Block {
    Block::Paragraph(words(text))
}

fn heading(level: u8, text: &str) -> Block {
    let content = words(text);
    Block::Heading { level, content }
}

fn entry(title: &str, level: u8, page: usize) -> OutlineEntry {
    OutlineEntry {
        title: title.to_string(),
        level,
        page: Some(page),
        top: None,
    }
}

/// The book of `blocks` with `outline`, titled after the file, `Aula`.
fn divided(blocks: Vec<Block>, outline: &[OutlineEntry]) -> (Book, Contents) {
    let model = DocumentModel {
        blocks,
        ..DocumentModel::default()
    };
    let facts = Facts {
        identifier: Uuid::nil(),
        file_stem: "Aula".to_string(),
        modified_at: 1_000,
    };
    book_of_pdf(model, outline, facts)
}

fn chapters(book: &Book) -> Vec<(&str, &[Block])> {
    let chapters = book.chapters.iter();
    chapters
        .map(|c| (c.title.as_str(), c.blocks.as_slice()))
        .collect()
}

/// Label, level, chapter and, with a mark, the block it comes before.
fn toc(contents: &Contents) -> Vec<(&str, u8, usize, Option<usize>)> {
    let before = |name: &String| {
        let mark = contents.marks.iter().find(|mark| mark.id == *name);
        mark.expect("the mark of the entry").before
    };
    let items = contents.toc.iter();
    items
        .map(|item| {
            let mark = item.mark.as_ref().map(before);
            (item.label.as_str(), item.level, item.chapter, mark)
        })
        .collect()
}

#[test]
fn outline_entries_of_the_first_level_open_the_chapters() {
    let blocks = vec![para("a"), Block::PageBreak, para("b")];
    let outline = [entry("Um", 1, 0), entry("Dois", 1, 1)];

    let (book, contents) = divided(blocks, &outline);

    let first = [para("a"), Block::PageBreak];
    let second = [para("b")];
    assert_eq!(chapters(&book), [("Um", &first[..]), ("Dois", &second[..])]);
    assert_eq!(toc(&contents), [("Um", 1, 0, None), ("Dois", 1, 1, None)]);
}

#[test]
fn outline_entry_finds_its_title_despite_ligatures_and_spacing() {
    let blocks = vec![
        heading(1, "Um"),
        para("x"),
        heading(2, "De \u{fb01} NITION"),
    ];
    let outline = [entry("Um", 1, 0), entry("Definition", 2, 0)];

    let (_, contents) = divided(blocks, &outline);

    assert_eq!(
        toc(&contents),
        [("Um", 1, 0, None), ("Definition", 2, 0, Some(2))]
    );
}

/// Where the entries named `titles`, all of the second level, are marked in
/// a chapter made of one heading of the first level and then `blocks`.
fn marked(titles: &[&str], blocks: Vec<Block>) -> Vec<Option<usize>> {
    let blocks = [vec![heading(1, "Um")], blocks].concat();
    let mut outline = vec![entry("Um", 1, 0)];
    outline.extend(titles.iter().map(|title| entry(title, 2, 0)));
    let (_, contents) = divided(blocks, &outline);
    let marks = toc(&contents).into_iter().skip(1);
    marks.map(|(.., before)| before).collect()
}

#[test]
fn outline_entry_finds_a_title_with_a_section_number() {
    let blocks = vec![
        para("x"),
        heading(2, "1.1 Setup"),
        heading(2, "A.2 Tools"),
        heading(2, "Results"),
        heading(2, "§3 Scope"),
    ];
    let titles = ["Setup", "Tools", "IV. Results", "Scope"];

    assert_eq!(
        marked(&titles, blocks),
        [Some(2), Some(3), Some(4), Some(5)]
    );
}

#[test]
fn outline_entry_named_after_a_chapter_number_finds_its_title() {
    let blocks = vec![para("x"), heading(2, "Clean Code")];

    assert_eq!(marked(&["Chapter 1: Clean Code"], blocks), [Some(2)]);
}

#[test]
fn outline_makes_a_heading_of_a_title_in_body_size() {
    let bold = Block::Paragraph(vec![Inline::Bold(words("Setup"))]);
    let italic = vec![Inline::Italic(words("Tools"))];
    let blocks = vec![heading(1, "Um"), bold, Block::Paragraph(italic.clone())];
    let outline = [
        entry("Um", 1, 0),
        entry("Setup", 2, 0),
        entry("Tools", 9, 0),
    ];

    let (book, _) = divided(blocks, &outline);

    let tools = Block::Heading {
        level: 6,
        content: italic,
    };
    let expected = [heading(1, "Um"), heading(2, "Setup"), tools];
    assert_eq!(chapters(&book), [("Um", &expected[..])]);
}

#[test]
fn outline_joins_a_title_split_in_two_blocks() {
    let blocks = vec![
        heading(1, "Um"),
        para("Chapter 2"),
        para("Meaningful"),
        heading(2, "Names"),
        para("x"),
    ];
    let outline = [
        entry("Um", 1, 0),
        entry("Chapter 2: Meaningful Names", 2, 0),
    ];

    let (book, contents) = divided(blocks, &outline);

    let content = ["Chapter 2", " ", "Meaningful", " ", "Names"].map(words);
    let title = Block::Heading {
        level: 2,
        content: content.concat(),
    };
    let expected = [heading(1, "Um"), title, para("x")];
    assert_eq!(chapters(&book), [("Um", &expected[..])]);
    assert_eq!(toc(&contents)[1].3, Some(1));
}

#[test]
fn outline_entry_at_the_start_of_a_paragraph_only_marks_it() {
    let start = para("Setup. Install the tools.");
    let other = para("The end.");
    let blocks = vec![heading(1, "Um"), start.clone(), other.clone()];
    let outline = [entry("Um", 1, 0), entry("Setup", 2, 0), entry("T", 2, 0)];

    let (book, contents) = divided(blocks, &outline);

    let expected = [heading(1, "Um"), start, other];
    assert_eq!(chapters(&book), [("Um", &expected[..])]);
    let entries = [
        ("Um", 1, 0, None),
        ("Setup", 2, 0, Some(1)),
        ("T", 2, 0, None),
    ];
    assert_eq!(toc(&contents), entries);
}

#[test]
fn outline_prefers_a_heading_to_a_paragraph_with_the_same_text() {
    let blocks = vec![para("Setup"), para("x"), heading(2, "Setup")];

    assert_eq!(marked(&["Setup"], blocks), [Some(3)]);
}

#[test]
fn repeated_titles_of_a_page_match_in_order() {
    let blocks = vec![heading(2, "Summary"), para("x"), heading(2, "Summary")];

    assert_eq!(marked(&["Summary", "Summary"], blocks), [Some(1), Some(3)]);
}

#[test]
fn outline_entry_finds_its_title_up_to_two_pages_ahead() {
    let page = |text: &str| vec![Block::PageBreak, heading(2, text)];
    let blocks = [vec![para("a")], page("b"), page("Index"), page("Glossary")].concat();

    assert_eq!(marked(&["Index", "Glossary"], blocks), [Some(5), None]);
}

#[test]
fn outline_entry_without_a_match_leads_to_its_page() {
    let blocks = vec![heading(1, "Um"), Block::PageBreak, para("x"), para("y")];
    let outline = [entry("Um", 1, 0), entry("Gone", 2, 1)];

    let (_, contents) = divided(blocks, &outline);

    assert_eq!(
        toc(&contents),
        [("Um", 1, 0, None), ("Gone", 2, 0, Some(2))]
    );
}

#[test]
fn outline_entry_without_a_page_leads_where_the_previous_one_does() {
    let blocks = vec![heading(1, "Um"), para("x"), heading(2, "Setup")];
    let unpaged = |title: &str| OutlineEntry {
        page: None,
        ..entry(title, 2, 0)
    };
    let outline = [
        unpaged("First"),
        entry("Um", 1, 0),
        entry("Setup", 2, 0),
        unpaged("Lost"),
    ];

    let (_, contents) = divided(blocks, &outline);

    let marks: Vec<Option<usize>> = toc(&contents).into_iter().map(|e| e.3).collect();
    assert_eq!(marks, [None, None, Some(2), Some(2)]);
}

#[test]
fn heading_the_outline_leaves_out_stays_below_its_entry() {
    let blocks = vec![
        heading(1, "Cover"),
        heading(1, "Um"),
        heading(1, "Aside"),
        heading(2, "Dois"),
        heading(1, "Note"),
        heading(5, "Deep"),
    ];
    let outline = [entry("Um", 1, 0), entry("Dois", 2, 0)];

    let (book, _) = divided(blocks, &outline);

    let levels = book.chapters.iter().flat_map(|c| &c.blocks);
    let levels: Vec<u8> = levels
        .filter_map(|block| match block {
            Block::Heading { level, .. } => Some(*level),
            _ => None,
        })
        .collect();
    assert_eq!(levels, [1, 1, 2, 2, 3, 5]);
}

#[test]
fn what_comes_before_the_first_entry_is_a_chapter_named_after_the_book() {
    let blocks = vec![para("cover"), Block::PageBreak, heading(1, "Um")];

    let (book, contents) = divided(blocks, &[entry("Um", 1, 1)]);

    let cover = [para("cover"), Block::PageBreak];
    let first = [heading(1, "Um")];
    assert_eq!(chapters(&book), [("Aula", &cover[..]), ("Um", &first[..])]);
    assert_eq!(toc(&contents), [("Um", 1, 1, None)]);
}

#[test]
fn outline_starting_at_a_deeper_level_still_opens_chapters() {
    let blocks = vec![para("a"), Block::PageBreak, para("b")];
    let outline = [entry("Um", 2, 0), entry("Dois", 2, 1)];

    let (book, _) = divided(blocks, &outline);

    let titles: Vec<&str> = chapters(&book).into_iter().map(|c| c.0).collect();
    assert_eq!(titles, ["Um", "Dois"]);
}

#[test]
fn outline_that_goes_back_keeps_the_order_of_the_book() {
    let blocks = vec![heading(1, "Um"), Block::PageBreak, heading(1, "Dois")];
    let outline = [entry("Dois", 1, 1), entry("Um", 1, 0)];

    let (book, contents) = divided(blocks, &outline);

    let titles: Vec<&str> = chapters(&book).into_iter().map(|c| c.0).collect();
    assert_eq!(titles, ["Um", "Dois"]);
    assert_eq!(toc(&contents), [("Dois", 1, 1, None), ("Um", 1, 0, None)]);
}

#[test]
fn book_of_a_pdf_without_outline_is_as_before() {
    let blocks = vec![heading(1, "Um"), para("a"), heading(1, "Dois")];

    let (book, contents) = divided(blocks, &[]);

    let first = [heading(1, "Um"), para("a")];
    let second = [heading(1, "Dois")];
    assert_eq!(chapters(&book), [("Um", &first[..]), ("Dois", &second[..])]);
    assert_eq!(toc(&contents), []);
    assert!(contents.marks.is_empty());
}

#[test]
fn chapters_inside_a_part_open_their_own() {
    let page = |text: &str| vec![para(text), Block::PageBreak];
    let blocks = ["a", "b", "c", "d", "e", "f", "g", "h"].map(page).concat();
    let outline = [
        entry("Part I: Money", 1, 0),
        entry("Multiplication", 2, 1),
        entry("PARTE 2", 1, 2),
        entry("Equality", 2, 3),
        entry("Partie iv. xUnit", 1, 4),
        entry("Franc", 2, 5),
        entry("Teil 3", 1, 6),
        entry("Money", 2, 7),
    ];

    let (book, _) = divided(blocks, &outline);

    let titles: Vec<&str> = chapters(&book).into_iter().map(|c| c.0).collect();
    assert_eq!(titles, outline.map(|entry| entry.title));
}

#[test]
fn entry_named_as_a_numbered_chapter_opens_one_at_any_level() {
    let page = |text: &str| vec![para(text), Block::PageBreak];
    let blocks = ["a", "b", "c", "d", "e", "f", "g"].map(page).concat();
    let outline = [
        entry("Um", 1, 0),
        entry("Chapter 1: Names", 2, 1),
        entry("CAPÍTULO II", 3, 2),
        entry("Capitulo 3 - Testes", 2, 3),
        entry("Chapitre 4.", 4, 4),
        entry("kapitel 5", 2, 5),
        entry("Capitolo VI", 3, 6),
    ];

    let (book, _) = divided(blocks, &outline);

    let titles: Vec<&str> = chapters(&book).into_iter().map(|c| c.0).collect();
    assert_eq!(titles, outline.map(|entry| entry.title));
}

#[test]
fn single_numbered_chapter_below_the_first_level_opens_none() {
    let blocks = vec![para("a"), Block::PageBreak, para("b")];
    let outline = [entry("Um", 1, 0), entry("Chapter 1: Names", 2, 1)];

    let (book, _) = divided(blocks, &outline);

    let titles: Vec<&str> = chapters(&book).into_iter().map(|c| c.0).collect();
    assert_eq!(titles, ["Um"]);
}

#[test]
fn sections_of_a_chapter_do_not_open_one() {
    let page = |text: &str| vec![para(text), Block::PageBreak];
    let blocks = ["a", "b", "c", "d", "e", "f", "g"].map(page).concat();
    let outline = [
        entry("Part 1", 1, 0),
        entry("Money", 2, 1),
        entry("Setup", 3, 2),
        entry("Fundamentos", 1, 3),
        entry("Chapter 1", 2, 4),
        entry("Names", 3, 5),
        entry("Chapter 2", 2, 6),
    ];

    let (book, _) = divided(blocks, &outline);

    let titles: Vec<&str> = chapters(&book).into_iter().map(|c| c.0).collect();
    let opening = ["Part 1", "Money", "Fundamentos", "Chapter 1", "Chapter 2"];
    assert_eq!(titles, opening);
}

#[test]
fn title_that_only_starts_with_the_word_part_is_no_part() {
    let page = |text: &str| vec![para(text), Block::PageBreak];
    let blocks = ["a", "b", "c", "d"].map(page).concat();
    let outline = [
        entry("Part-time work", 1, 0),
        entry("Hours", 2, 1),
        entry("Partes do livro", 1, 2),
        entry("Capa", 2, 3),
    ];

    let (book, _) = divided(blocks, &outline);

    let titles: Vec<&str> = chapters(&book).into_iter().map(|c| c.0).collect();
    assert_eq!(titles, ["Part-time work", "Partes do livro"]);
}

#[test]
fn part_and_chapter_on_the_same_block_open_one() {
    let blocks = vec![para("a"), Block::PageBreak, para("b")];
    let outline = [entry("Part 1", 1, 0), entry("Money", 2, 0)];

    let (book, _) = divided(blocks.clone(), &outline);

    assert_eq!(chapters(&book), [("Part 1", &blocks[..])]);
}

#[test]
fn toc_stays_nested_when_chapters_inside_parts_open() {
    let page = |text: &str| vec![para(text), Block::PageBreak];
    let blocks = ["a", "b", "c"].map(page).concat();
    let outline = [
        entry("Part 1", 1, 0),
        entry("Money", 2, 1),
        entry("Setup", 3, 2),
    ];

    let (_, contents) = divided(blocks, &outline);

    let entries = [
        ("Part 1", 1, 0, None),
        ("Money", 2, 1, None),
        ("Setup", 3, 1, Some(2)),
    ];
    assert_eq!(toc(&contents), entries);
}
