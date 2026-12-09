//! What the document view shows around the stage: breadcrumb, badge,
//! conversion menu and where the user stopped (Design spec 05; specs 06
//! and 08).

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::Result;
use crate::documents::{Document, Format};
use crate::images::displayed_size;
use crate::paths::RelativePath;
use crate::recents::ReadingPosition;
use crate::workspace::Workspace;

/// A document as the document view opens it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DocumentView {
    pub document: Document,
    /// Names of the project and folders it is in, outermost first; empty at
    /// the root.
    pub folders: Vec<String>,
    /// It is the result of a conversion (spec 04, derived documents).
    pub derived: bool,
    /// Formats it can be converted to (spec 08).
    pub conversion_targets: Vec<Format>,
    /// Where the user stopped reading it, if anywhere (spec 06).
    pub position: Option<ReadingPosition>,
    /// Pixels of an image, after the EXIF orientation (spec 13).
    pub width: Option<u32>,
    pub height: Option<u32>,
}

impl Workspace {
    /// The document `id` with what the view shows around its content.
    pub fn document_view(&self, id: Uuid) -> Result<DocumentView> {
        let document = self.document(id)?;
        let size = self.displayed_size(&document)?;
        Ok(DocumentView {
            width: size.map(|(width, _)| width),
            height: size.map(|(_, height)| height),
            folders: folder_names(&document.path),
            derived: self.converted_from(id)?.is_some(),
            conversion_targets: conversion_targets(&document),
            position: self.position(id)?,
            document,
        })
    }
}

impl Workspace {
    /// The oriented pixel size of the image `document`; none for any other
    /// document (spec 13).
    fn displayed_size(&self, document: &Document) -> Result<Option<(u32, u32)>> {
        if !document.valid {
            return Ok(None);
        }
        displayed_size(&document.path.resolve(self.root()), document.format)
    }
}

/// The convertible formats convert to one another (spec 08, the 12
/// conversions); an invalid document cannot be read, so it converts to none,
/// and the other formats are neither sources nor targets.
fn conversion_targets(document: &Document) -> Vec<Format> {
    if !document.valid || !Format::CONVERTIBLE.contains(&document.format) {
        return Vec::new();
    }
    let others = Format::CONVERTIBLE
        .into_iter()
        .filter(|format| *format != document.format);
    others.collect()
}

/// The names of the directories above `path`, outermost first.
pub(super) fn folder_names(path: &RelativePath) -> Vec<String> {
    let Some(parent) = path.parent() else {
        return Vec::new();
    };
    let names = parent.as_bytes().split(|byte| *byte == b'/');
    names
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use crate::documents::test_docs::write_doc;
    use crate::images::test_images::{Exif, jpeg, png, png_declaring};
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
        let path = write_doc(workspace, path, content);
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn document_view_lists_breadcrumb_folders() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let nested = indexed(&workspace, "Faculdade/Prova/Nota.txt", b"texto");
        let loose = indexed(&workspace, "Solta.txt", b"texto");

        let nested = workspace.document_view(nested).unwrap();
        let loose = workspace.document_view(loose).unwrap();

        assert_eq!(nested.folders, ["Faculdade", "Prova"]);
        assert_eq!(loose.folders, Vec::<String>::new());
    }

    /// `source` converted to `target`, as spec 08 records it.
    fn link(workspace: &Workspace, source: Uuid, target: Uuid) {
        let sql = "INSERT INTO conversions VALUES (?1, ?2, ?3, 'txt', 'md', 0, 0, 0)";
        let id = workspace.ids.new_id().to_string();
        workspace
            .conn()
            .execute(sql, (id, source.to_string(), target.to_string()))
            .unwrap();
    }

    #[test]
    fn document_view_marks_derived_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let source = indexed(&workspace, "Nota.txt", b"texto");
        let derived = indexed(&workspace, "Nota.md", b"texto");
        link(&workspace, source, derived);

        let flags = [source, derived].map(|id| workspace.document_view(id).unwrap().derived);

        assert_eq!(flags, [false, true]);
    }

    #[test]
    fn document_view_offers_other_formats_as_conversion_targets() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let md = indexed(&workspace, "Nota.md", b"# Nota");

        let view = workspace.document_view(md).unwrap();

        assert_eq!(
            view.conversion_targets,
            [Format::Pdf, Format::Docx, Format::Txt]
        );
    }

    #[test]
    fn document_view_of_invalid_document_offers_no_conversion() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        // Not a PDF inside: indexed as invalid (spec 04).
        let invalid = indexed(&workspace, "Fatura.pdf", b"texto");

        let view = workspace.document_view(invalid).unwrap();

        assert_eq!(view.conversion_targets, []);
    }

    #[test]
    fn document_view_includes_saved_position() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let txt = indexed(&workspace, "Nota.txt", b"texto");
        workspace.record_opened(txt).unwrap();
        let stopped = ReadingPosition::Scroll { fraction: 0.25 };
        workspace.save_position(txt, stopped).unwrap();

        let view = workspace.document_view(txt).unwrap();

        assert_eq!(view.position, Some(stopped));
    }

    #[test]
    fn document_view_of_new_formats_offers_no_conversion() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let png = b"\x89PNG\r\n\x1a\n";
        let csv = indexed(&workspace, "Dados.csv", b"a,b\n1,2\n");
        let jpeg = indexed(&workspace, "Foto.jpg", b"\xff\xd8\xff\xe0");
        let png = indexed(&workspace, "Logo.png", png);

        let targets =
            [csv, jpeg, png].map(|id| workspace.document_view(id).unwrap().conversion_targets);

        assert_eq!(targets, [[], [], []]);
    }

    fn view_of(workspace: &Workspace, name: &str, content: &[u8]) -> Result<DocumentView> {
        workspace.document_view(indexed(workspace, name, content))
    }

    #[test]
    fn document_view_of_jpeg_has_rotated_width_and_height() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let exif = Exif {
            orientation: Some(6),
            ..Exif::default()
        };

        let view = view_of(&workspace, "Foto.jpg", &jpeg(4, 3, Some(&exif))).unwrap();

        assert_eq!((view.width, view.height), (Some(3), Some(4)));
    }

    #[test]
    fn document_view_of_png_has_width_and_height() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        let view = view_of(&workspace, "Logo.png", &png(5, 2)).unwrap();

        assert_eq!((view.width, view.height), (Some(5), Some(2)));
    }

    #[test]
    fn document_view_of_non_image_has_no_dimensions() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        let view = view_of(&workspace, "Nota.txt", b"texto").unwrap();

        assert_eq!((view.width, view.height), (None, None));
    }

    #[test]
    fn document_view_of_image_above_limit_fails_with_image_too_large() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        let result = view_of(&workspace, "Imensa.png", &png_declaring(50_000, 50_000));

        assert!(matches!(
            result,
            Err(Error::ImageTooLarge {
                max_megapixels: 100
            })
        ));
    }

    #[test]
    fn document_view_of_corrupt_image_has_no_dimensions_and_does_not_fail() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        let view = view_of(&workspace, "Quebrada.jpg", b"\xff\xd8\xff\x01garbage").unwrap();

        assert_eq!((view.width, view.height), (None, None));
    }

    #[test]
    fn image_has_no_saved_reading_position() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Logo.png", &png(2, 2));
        workspace.record_opened(id).unwrap();

        let saved = workspace.save_position(id, ReadingPosition::Scroll { fraction: 0.5 });

        assert!(matches!(saved, Err(Error::InvalidPosition)));
        assert_eq!(workspace.document_view(id).unwrap().position, None);
    }
}
