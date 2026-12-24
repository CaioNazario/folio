//! Where each page of the PDF starts in the chapters of its book.

use crate::model::Block;
use crate::writers::{BookChapter, PageStart};

/// The start of each page labeled in `labels`, found by the page breaks of
/// the `chapters`: the first block of the book, and the one after each
/// break. After a break that ends the book, the break itself.
///
/// The book drops a first chapter of page breaks only: the pages it held
/// start with the book, so one break per page but the first is expected.
pub fn page_starts(chapters: &[BookChapter], labels: Vec<String>) -> Vec<PageStart> {
    let mut labels = labels.into_iter();
    let mut pages = Vec::new();
    let kept = blocks_of(chapters).filter(|(.., block)| **block == Block::PageBreak);
    let mut waiting = labels.len().saturating_sub(kept.count()).max(1);
    let mut last = None;
    for (chapter, before, block) in blocks_of(chapters) {
        pages.extend(starting(&mut labels, waiting, chapter, before));
        waiting = usize::from(*block == Block::PageBreak);
        last = Some((chapter, before));
    }
    if let Some((chapter, before)) = last {
        pages.extend(starting(&mut labels, waiting, chapter, before));
    }
    pages
}

/// Every block of the book, with its chapter and its index there.
fn blocks_of(chapters: &[BookChapter]) -> impl Iterator<Item = (usize, usize, &Block)> {
    chapters.iter().enumerate().flat_map(|(number, chapter)| {
        let blocks = chapter.blocks.iter().enumerate();
        blocks.map(move |(index, block)| (number, index, block))
    })
}

/// The next `count` pages, all starting at the same block.
fn starting(
    labels: &mut impl Iterator<Item = String>,
    count: usize,
    chapter: usize,
    before: usize,
) -> impl Iterator<Item = PageStart> {
    labels.take(count).map(move |label| PageStart {
        label,
        chapter,
        before,
    })
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::Read;

    use uuid::Uuid;

    use super::*;
    use crate::conversion::epub::book::{Facts, book_of_pdf};
    use crate::documents::Format;
    use crate::documents::test_docs::write_doc;
    use crate::model::{Block, DocumentModel, Inline};
    use crate::readers::test_pdf::{Writer, content, text};
    use crate::workspace::test_env::TestEnv;

    fn para(text: &str) -> Block {
        Block::Paragraph(vec![Inline::Text(text.to_string())])
    }

    fn title(text: &str) -> Block {
        Block::Heading {
            level: 1,
            content: vec![Inline::Text(text.to_string())],
        }
    }

    /// The label, chapter and block of each page of the book of `blocks`,
    /// whose pages are numbered from 1.
    fn starts_of(blocks: Vec<Block>) -> Vec<(String, usize, usize)> {
        let pages = 1 + blocks.iter().filter(|b| **b == Block::PageBreak).count();
        let labels = (1..=pages).map(|page| page.to_string()).collect();
        let model = DocumentModel {
            blocks,
            ..DocumentModel::default()
        };
        let facts = Facts {
            identifier: Uuid::nil(),
            file_stem: "Aula".to_string(),
            modified_at: 0,
        };
        let (book, _) = book_of_pdf(model, &[], facts);
        let starts = page_starts(&book.chapters, labels).into_iter();
        starts
            .map(|page| (page.label, page.chapter, page.before))
            .collect()
    }

    fn at(label: &str, chapter: usize, before: usize) -> (String, usize, usize) {
        (label.to_string(), chapter, before)
    }

    #[test]
    fn book_starts_a_page_after_each_page_break() {
        let blocks = vec![para("a"), Block::PageBreak, para("b"), para("c")];

        assert_eq!(starts_of(blocks), [at("1", 0, 0), at("2", 0, 2)]);
    }

    #[test]
    fn page_that_starts_with_a_chapter_is_marked_in_it() {
        let blocks = vec![
            title("Um"),
            para("a"),
            Block::PageBreak,
            title("Dois"),
            para("b"),
        ];

        assert_eq!(starts_of(blocks), [at("1", 0, 0), at("2", 1, 0)]);
    }

    #[test]
    fn empty_pages_keep_their_labels() {
        // A blank cover, two blank pages in the middle and one at the end.
        let blocks = vec![
            Block::PageBreak,
            title("Um"),
            Block::PageBreak,
            Block::PageBreak,
            title("Dois"),
            Block::PageBreak,
        ];

        let starts = starts_of(blocks);

        let expected = [
            at("1", 0, 0),
            at("2", 0, 0),
            at("3", 0, 2),
            at("4", 1, 0),
            at("5", 1, 1),
        ];
        assert_eq!(starts, expected);
    }

    /// A PDF of two pages, numbered in roman by its `/PageLabels`.
    fn roman_pdf() -> Vec<u8> {
        let mut writer = Writer::default();
        let pages = ["Um", "Dois"].map(|word| content(&[text(word, 72.0, 700.0)]));
        writer.document(&pages, "", "<< >>");
        let labels = "/PageLabels << /Nums [0 << /S /r >>] >>";
        let catalog = format!("<< /Type /Catalog /Pages 2 0 R {labels} >>");
        writer.objects[0] = catalog.into_bytes();
        writer.finish()
    }

    #[test]
    fn convert_pdf_to_epub_lists_the_pages_by_label() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let path = write_doc(&workspace, "Aula.pdf", &roman_pdf());
        let original = workspace.index_file(&path).unwrap().unwrap().id;

        let derivative = workspace.convert(original, Format::Epub, None).unwrap();

        let path = derivative.path.resolve(workspace.root());
        let mut archive = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
        let mut nav = String::new();
        let mut entry = archive.by_name("EPUB/nav.xhtml").unwrap();
        entry.read_to_string(&mut nav).unwrap();
        assert!(nav.contains("#page-i\">i</a>"), "{nav}");
        assert!(nav.contains("#page-ii\">ii</a>"), "{nav}");
    }
}
