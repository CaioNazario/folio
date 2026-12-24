use std::io::Cursor;

use uuid::Uuid;

use super::*;
use crate::documents::test_docs::write_doc;
use crate::epub::TocEntry;
use crate::epub::read_epub_metadata;
use crate::readers::Package;
use crate::workspace::test_env::TestEnv;

const IDENTIFIER: Uuid = Uuid::from_u128(0x1234_5678_9abc_def0_1234_5678_9abc_def0);
/// 2026-03-19T08:15:00Z.
const MODIFIED: i64 = 1_773_908_100_000;

/// A book titled "Livro" with `chapters`.
pub(super) fn book(chapters: Vec<BookChapter>) -> Book {
    Book {
        identifier: IDENTIFIER,
        title: "Livro".to_string(),
        language: "pt-BR".to_string(),
        modified_at: MODIFIED,
        metadata: Metadata::default(),
        chapters,
    }
}

pub(super) fn chapter(title: &str, blocks: Vec<Block>) -> BookChapter {
    BookChapter {
        title: title.to_string(),
        blocks,
    }
}

pub(super) fn paragraph(text: &str) -> Block {
    Block::Paragraph(vec![crate::model::Inline::Text(text.to_string())])
}

/// The bytes of `book` written as an EPUB.
pub(super) fn written(book: Book) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    write_epub(book, &mut out).unwrap();
    out.into_inner()
}

/// A book with one chapter of one paragraph.
fn small_book() -> Book {
    book(vec![chapter("Um", vec![paragraph("Texto.")])])
}

#[test]
fn write_epub_starts_with_the_stored_mimetype() {
    let bytes = written(small_book());

    // Local header: method at 8, extra field length at 28, name at 30.
    assert_eq!(
        bytes.get(30..58),
        Some(&b"mimetypeapplication/epub+zip"[..])
    );
    assert_eq!((&bytes[8..10], &bytes[28..30]), (&[0, 0][..], &[0, 0][..]));
}

/// The text of the file `name` of the package `bytes`.
pub(super) fn part(bytes: &[u8], name: &str) -> String {
    let mut package = Package::open(bytes).unwrap();
    String::from_utf8(package.bytes(name).unwrap().unwrap_or_default()).unwrap()
}

#[test]
fn write_epub_points_the_container_to_the_package() {
    let bytes = written(small_book());

    let mut package = Package::open(&bytes).unwrap();
    let container = package.optional_xml("META-INF/container.xml").unwrap();
    let rootfile = container.and_then(|c| c.descendants("rootfile").first().copied().cloned());
    let target = rootfile.map(|r| {
        let path = r.attribute("full-path").map(str::to_string);
        let media = r.attribute("media-type").map(str::to_string);
        (path, media)
    });

    assert_eq!(
        target,
        Some((
            Some("EPUB/package.opf".to_string()),
            Some("application/oebps-package+xml".to_string())
        ))
    );
}

#[test]
fn write_epub_metadata_reads_back() {
    let mut book = small_book();
    book.metadata = Metadata {
        author: Some("Ana".to_string()),
        subject: Some("Ótica".to_string()),
        keywords: vec!["luz".to_string(), "lentes".to_string()],
        // 2026-03-18T21:30:00Z.
        created_at: Some(1_773_869_400_000),
        ..Metadata::default()
    };

    let read = read_epub_metadata(&written(book)).unwrap_or_default();

    let found = (read.title, read.author, read.keywords);
    let expected = (
        Some("Livro".to_string()),
        Some("Ana".to_string()),
        vec!["luz".to_string(), "lentes".to_string()],
    );
    assert_eq!(found, expected);
    assert_eq!(read.created_at, Some(1_773_869_400_000));
    assert_eq!(read.modified_at, Some(MODIFIED));
    assert_eq!(read.extra["language"], "pt-BR");
    assert_eq!(read.extra["description"], "Ótica");
}

#[test]
fn write_epub_leaves_out_missing_metadata() {
    let mut book = small_book();
    book.metadata = Metadata {
        author: Some("  ".to_string()),
        keywords: vec![String::new()],
        ..Metadata::default()
    };

    let opf = part(&written(book), "EPUB/package.opf");

    let written = ["dc:creator", "dc:subject", "dc:description", "dc:date"]
        .map(|name| opf.contains(&format!("<{name}")));
    assert_eq!(written, [false; 4], "{opf}");
}

/// What the core's reader opens `book` as, once written: its table of
/// contents and the HTML of each chapter.
fn opened(book: Book) -> (Vec<TocEntry>, Vec<String>) {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let path = write_doc(&workspace, "Livro.epub", &written(book));
    let id = workspace.index_file(&path).unwrap().unwrap().id;
    let open = workspace.open_epub(id).unwrap();
    let chapters = (1..)
        .zip(&open.chapters)
        .map(|(number, _)| workspace.epub_chapter(id, number).unwrap().html);
    (open.toc, chapters.collect())
}

fn entry(label: &str, chapter: u32) -> TocEntry {
    TocEntry {
        label: label.to_string(),
        chapter: Some(chapter),
        anchor: None,
        children: Vec::new(),
    }
}

#[test]
fn write_epub_lists_chapters_in_the_spine_and_in_the_toc() {
    let chapters = vec![
        chapter("Um", vec![paragraph("Primeiro.")]),
        chapter("Dois", vec![paragraph("Segundo.")]),
    ];

    let (toc, chapters) = opened(book(chapters));

    assert_eq!(chapters.len(), 2);
    assert_eq!(toc, [entry("Um", 1), entry("Dois", 2)]);
}

#[test]
fn write_epub_names_a_chapter_without_title_after_the_book() {
    let chapters = vec![
        chapter(" ", vec![paragraph("Capa.")]),
        chapter("Um", vec![paragraph("Texto.")]),
    ];

    let bytes = written(book(chapters));

    let nav = part(&bytes, "EPUB/nav.xhtml");
    assert!(
        nav.contains(r#"<a href="chapter-001.xhtml">Livro</a>"#),
        "{nav}"
    );
}

/// A book with an image in each of its two chapters.
fn illustrated_book() -> Book {
    let picture = || Block::Image {
        bytes: b"png".to_vec(),
        mime: "image/png".to_string(),
        alt: String::new(),
    };
    book(vec![
        chapter("Um", vec![paragraph("a"), picture()]),
        chapter("Dois", vec![paragraph("b"), picture()]),
    ])
}

#[test]
fn write_epub_is_the_same_for_the_same_book() {
    let first = written(illustrated_book());
    let second = written(illustrated_book());

    assert!(first == second, "the two packages differ");
}

#[test]
fn write_epub_writes_a_chapter_before_taking_the_next() {
    let bytes = written(illustrated_book());

    // The entries, in the order they went into the output.
    let zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let names: Vec<String> = (0..zip.len())
        .filter_map(|index| Some(zip.name_for_index(index)?.ok()?.into_owned()))
        .collect();

    assert_eq!(
        names,
        [
            "mimetype",
            "META-INF/container.xml",
            "EPUB/style.css",
            "EPUB/images/image-001.png",
            "EPUB/chapter-001.xhtml",
            "EPUB/images/image-002.png",
            "EPUB/chapter-002.xhtml",
            "EPUB/nav.xhtml",
            "EPUB/package.opf",
        ]
    );
}

/// An output with room for `room` bytes, as a full disk.
struct Full {
    out: Cursor<Vec<u8>>,
    room: u64,
}

impl Write for Full {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.out.position() + bytes.len() as u64 > self.room {
            return Err(io::ErrorKind::StorageFull.into());
        }
        self.out.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for Full {
    fn seek(&mut self, position: io::SeekFrom) -> io::Result<u64> {
        self.out.seek(position)
    }
}

#[test]
fn write_epub_fails_when_the_output_fails() {
    let whole = written(illustrated_book()).len() as u64;

    // Full from the start, halfway, and at the last byte.
    let errors = [0, whole / 2, whole - 1].map(|room| {
        let out = Full {
            out: Cursor::new(Vec::new()),
            room,
        };
        let result = write_epub(illustrated_book(), out);
        result.err().map(|error| error.kind())
    });

    assert_eq!(errors, [Some(io::ErrorKind::StorageFull); 3]);
}
