//! The book of a PDF's document model.

use uuid::Uuid;

use super::language::language_of;
use super::outline;
use crate::readers::OutlineEntry;

use crate::model::{Block, DocumentModel, Inline};
use crate::writers::{Book, BookChapter, Contents};

/// What a book takes from outside the document model.
pub struct Facts {
    pub identifier: Uuid,
    /// The file name without its extension.
    pub file_stem: String,
    /// In ms UTC.
    pub modified_at: i64,
}

/// The book of a PDF and its table of contents, both following the `outline`
/// of the PDF when it has one.
pub fn book_of_pdf(
    model: DocumentModel,
    outline: &[OutlineEntry],
    facts: Facts,
) -> (Book, Contents) {
    if outline.is_empty() {
        return (book_of(model, facts), Contents::default());
    }
    let mut book = book_around(&model, facts);
    let (chapters, contents) = outline::divide(model.blocks, outline, &book.title);
    book.chapters = chapters;
    (book, contents)
}

pub fn book_of(model: DocumentModel, facts: Facts) -> Book {
    let mut book = book_around(&model, facts);
    book.chapters = chapters_of(model.blocks, &book.title);
    book
}

/// The book of `model` before its blocks are divided into chapters.
fn book_around(model: &DocumentModel, facts: Facts) -> Book {
    Book {
        identifier: facts.identifier,
        language: language_of(&model.blocks).to_string(),
        modified_at: facts.modified_at,
        metadata: model.metadata.clone(),
        chapters: Vec::new(),
        title: title_of(model, &facts),
    }
}

/// `book` in the language its original declares, which wins over the one
/// detected in the text.
pub fn declaring(mut book: Book, language: Option<String>) -> Book {
    book.language = language.unwrap_or(book.language);
    book
}

/// The PDF's title; without one, the file name.
fn title_of(model: &DocumentModel, facts: &Facts) -> String {
    let title = model.metadata.title.as_ref();
    let title = title.filter(|title| !title.trim().is_empty());
    title.unwrap_or(&facts.file_stem).clone()
}

fn chapters_of(blocks: Vec<Block>, book_title: &str) -> Vec<BookChapter> {
    let Some(level) = split_level(&blocks) else {
        return vec![chapter(book_title.to_string(), blocks)];
    };
    let mut chapters = split_at(blocks, level, book_title);
    if is_blank(&chapters[0]) {
        chapters.remove(0);
    }
    chapters
}

/// The chapters opened by each heading of `level`, after the one holding
/// what comes before the first of them.
fn split_at(blocks: Vec<Block>, level: u8, book_title: &str) -> Vec<BookChapter> {
    let mut chapters = Vec::new();
    let mut current = chapter(book_title.to_string(), Vec::new());
    for block in blocks {
        if let Some(title) = chapter_title(&block, level) {
            let next = chapter(title, Vec::new());
            chapters.push(std::mem::replace(&mut current, next));
        }
        current.blocks.push(block);
    }
    chapters.push(current);
    chapters
}

fn chapter(title: String, blocks: Vec<Block>) -> BookChapter {
    BookChapter { title, blocks }
}

/// Nothing but page breaks.
fn is_blank(chapter: &BookChapter) -> bool {
    let mut blocks = chapter.blocks.iter();
    blocks.all(|block| *block == Block::PageBreak)
}

/// The highest heading level used more than once.
fn split_level(blocks: &[Block]) -> Option<u8> {
    let used_again = |level: &u8| {
        let used = blocks.iter().filter_map(heading_level);
        used.filter(|other| other == level).count() > 1
    };
    let levels = blocks.iter().filter_map(heading_level);
    levels.filter(used_again).min()
}

fn heading_level(block: &Block) -> Option<u8> {
    match block {
        Block::Heading { level, .. } => Some(*level),
        _ => None,
    }
}

/// The title of the chapter `block` opens, when it is a heading of `level`.
fn chapter_title(block: &Block, level: u8) -> Option<String> {
    match block {
        Block::Heading {
            level: found,
            content,
        } if *found == level => Some(plain(content)),
        _ => None,
    }
}

pub(super) fn plain(content: &[Inline]) -> String {
    content.iter().map(plain_inline).collect()
}

fn plain_inline(inline: &Inline) -> String {
    match inline {
        Inline::Text(text) | Inline::Code(text) => text.clone(),
        Inline::Bold(content) | Inline::Italic(content) => plain(content),
        Inline::Link { content, .. } => plain(content),
        Inline::LineBreak => " ".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Metadata;

    fn heading(level: u8, text: &str) -> Block {
        let content = vec![Inline::Text(text.to_string())];
        Block::Heading { level, content }
    }

    fn para(text: &str) -> Block {
        Block::Paragraph(vec![Inline::Text(text.to_string())])
    }

    fn book(title: Option<&str>, blocks: Vec<Block>) -> Book {
        let model = DocumentModel {
            metadata: Metadata {
                title: title.map(str::to_string),
                ..Metadata::default()
            },
            blocks,
            ..DocumentModel::default()
        };
        let facts = Facts {
            identifier: Uuid::nil(),
            file_stem: "Aula".to_string(),
            modified_at: 1_000,
        };
        book_of(model, facts)
    }

    fn chapters(book: Book) -> Vec<(String, Vec<Block>)> {
        let chapters = book.chapters.into_iter();
        chapters.map(|c| (c.title, c.blocks)).collect()
    }

    #[test]
    fn book_starts_a_chapter_at_each_top_title() {
        let blocks = vec![
            Block::PageBreak,
            heading(1, "Um"),
            para("a"),
            heading(1, "Dois"),
            heading(2, "Sub"),
        ];

        let book = book(Some("Livro"), blocks);

        let first = vec![heading(1, "Um"), para("a")];
        let second = vec![heading(1, "Dois"), heading(2, "Sub")];
        let expected = [("Um".to_string(), first), ("Dois".to_string(), second)];
        assert_eq!(chapters(book), expected);
    }

    fn titles(book: Book) -> Vec<String> {
        book.chapters.into_iter().map(|c| c.title).collect()
    }

    #[test]
    fn book_skips_a_top_level_used_once() {
        let blocks = vec![
            heading(1, "Capa"),
            heading(2, "Um"),
            para("a"),
            heading(2, "Dois"),
        ];

        let book = book(Some("Livro"), blocks);

        let titles = titles(book);
        assert!(
            titles.ends_with(&["Um".to_string(), "Dois".to_string()]),
            "{titles:?}"
        );
        assert!(!titles.contains(&"Capa".to_string()), "{titles:?}");
    }

    #[test]
    fn book_keeps_what_comes_before_the_first_title_in_its_own_chapter() {
        let blocks = vec![para("créditos"), heading(1, "Um"), heading(1, "Dois")];

        let book = book(Some("Livro"), blocks);

        let preamble = ("Livro".to_string(), vec![para("créditos")]);
        let chapters = chapters(book);
        assert_eq!(chapters.len(), 3);
        assert_eq!(chapters[0], preamble);
    }

    #[test]
    fn book_without_titles_is_one_chapter() {
        let blocks = vec![para("a"), Block::PageBreak, para("b")];

        let book = book(Some("Livro"), blocks.clone());

        assert_eq!(chapters(book), [("Livro".to_string(), blocks)]);
    }

    #[test]
    fn book_takes_the_file_name_when_the_pdf_has_no_title() {
        for title in [None, Some("  ")] {
            let book = book(title, vec![para("a")]);

            assert_eq!(book.title, "Aula", "{title:?}");
            assert_eq!(book.chapters[0].title, "Aula", "{title:?}");
        }
    }

    #[test]
    fn book_of_an_empty_document_has_one_chapter() {
        let book = book(None, Vec::new());

        assert_eq!(chapters(book), [("Aula".to_string(), Vec::new())]);
    }
}
