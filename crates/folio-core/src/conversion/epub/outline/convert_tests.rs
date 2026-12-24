//! The conversion by id of a PDF with an outline.

use uuid::Uuid;

use super::find::places;
use crate::documents::Format;
use crate::documents::test_docs::write_doc;
use crate::model::{Block, Inline};
use crate::readers::read_pdf_book;
use crate::readers::test_pdf::{Writer, content, text};
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;

/// Two pages, a title on each, bookmarked as `Um` with `Dois` under it.
fn outlined() -> Vec<u8> {
    let pages = [
        content(&[text("Um", 72.0, 700.0)]),
        content(&[text("Dois", 72.0, 700.0)]),
    ];
    let mut writer = Writer::default();
    writer.document(&pages, "", "<< >>");
    writer.add("<< /Type /Outlines /First 15 0 R >>");
    writer.add("<< /Title (Um) /Dest [10 0 R /Fit] /First 16 0 R >>");
    writer.add("<< /Title (Dois) /Dest [12 0 R /Fit] >>");
    writer.objects[0] = b"<< /Type /Catalog /Pages 2 0 R /Outlines 14 0 R >>".to_vec();
    writer.finish()
}

fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, path, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

#[test]
fn convert_pdf_with_outline_to_epub_nests_its_table_of_contents() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let original = indexed(&workspace, "Aula.pdf", &outlined());

    let derivative = workspace.convert(original, Format::Epub, None).unwrap();

    let toc = workspace.open_epub(derivative.id).unwrap().toc;
    let top: Vec<&str> = toc.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(top, ["Um"]);
    let under: Vec<&str> = toc[0].children.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(under, ["Dois"]);
    assert!(toc[0].children[0].anchor.is_some());
}

/// A paragraph that runs from page one into page two, where it ends above
/// the title `Dois`, the one bookmark of the book.
fn title_below_a_joined_paragraph() -> Vec<u8> {
    let open = "Aos dez dias do mes de marco reuniram-se os socios na sede da";
    let pages = [
        content(&[text(open, 72.0, 80.0)]),
        content(&[
            text("empresa.", 72.0, 700.0),
            text("Dois", 72.0, 600.0),
            text("Fim.", 72.0, 500.0),
        ]),
    ];
    let mut writer = Writer::default();
    writer.document(&pages, "", "<< >>");
    writer.add("<< /Type /Outlines /First 15 0 R >>");
    writer.add("<< /Title (Dois) /Dest [12 0 R /Fit] >>");
    writer.objects[0] = b"<< /Type /Catalog /Pages 2 0 R /Outlines 14 0 R >>".to_vec();
    writer.finish()
}

#[test]
fn outline_entry_still_finds_its_title_after_a_joined_paragraph() {
    let bytes = title_below_a_joined_paragraph();
    let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();

    let places = places(&book.model.blocks, &book.outline);

    let title = Block::Paragraph(vec![Inline::Text("Dois".to_string())]);
    assert_eq!(book.model.blocks[places[0].at], title);
    assert_eq!(places[0].titles, 1);
}
