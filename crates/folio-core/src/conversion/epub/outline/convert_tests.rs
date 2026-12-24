//! The conversion by id of a PDF with an outline.

use uuid::Uuid;

use crate::documents::Format;
use crate::documents::test_docs::write_doc;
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
