//! ODT → PDF: the PDF the Reader composes, published as it is (spec 08).
//! ODT → MD and TXT do not live here: they go through `read_model`
//! (`read.rs`) and the MD and TXT writers; only their tests are kept here.

use std::path::PathBuf;

use uuid::Uuid;

use super::write::publish_bytes;
use super::{Control, Stage, derivative_name};
use crate::documents::{Document, Format};
use crate::model::DocumentModel;
use crate::workspace::Workspace;
use crate::writers::{compose_odt_pdf, write_pdf};
use crate::{Error, Result};

impl Workspace {
    /// Publishes the PDF composed from the ODT `bytes` next to `original`.
    /// The bytes are freed before the PDF is published.
    pub(super) fn publish_odt_pdf(
        &self,
        original: &Document,
        bytes: Vec<u8>,
        control: &Control,
    ) -> Result<PathBuf> {
        if control.is_cancelled() {
            return Err(Error::ConversionCancelled(original.id));
        }
        let pdf = odt_pdf(original.id, &bytes)?;
        drop(bytes);
        control.report(Stage::Writing, None);
        let full = original.path.resolve(self.root());
        let dir = full.parent().unwrap_or(self.root());
        let name = derivative_name(original, Format::Pdf);
        publish_bytes(self.tmp_dir(), dir, &name, &pdf, control)
            .map_err(|failure| failure.into_error(original.id))
    }
}

/// The Reader's PDF of the ODT `id`; an ODT without content gets a blank
/// page, never an empty file.
fn odt_pdf(id: Uuid, bytes: &[u8]) -> Result<Vec<u8>> {
    let pdf = compose_odt_pdf(bytes).map_err(|e| Error::read(id, e))?;
    if !pdf.is_empty() {
        return Ok(pdf);
    }
    write_pdf(&DocumentModel::default()).map_err(|reason| Error::write(id, &reason))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use uuid::Uuid;

    use super::*;
    use crate::documents::test_docs::write_doc;
    use crate::readers::read_pdf;
    use crate::readers::test_docx::zip_of;
    use crate::readers::test_odt::{odt, odt_with, protected_odt};
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
        let path = write_doc(workspace, path, content);
        workspace.index_file(&path).unwrap().unwrap().id
    }

    fn odt_paragraph(text: &str) -> Vec<u8> {
        odt(&format!("<text:p>{text}</text:p>"))
    }

    #[test]
    fn converting_odt_to_pdf_publishes_the_composed_pdf() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let bytes = odt_paragraph("Olá, mundo");
        let odt = indexed(&workspace, "Carta.odt", &bytes);

        let derivative = workspace.convert(odt, Format::Pdf, None).unwrap();

        assert_eq!(derivative.path.display(), "Carta.pdf");
        let written = fs::read(workspace.root().join("Carta.pdf")).unwrap();
        assert_eq!(written, compose_odt_pdf(&bytes).unwrap());
    }

    #[test]
    fn converting_odt_to_pdf_records_converted_to() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Carta.odt", &odt_paragraph("oi"));

        let derivative = workspace.convert(odt, Format::Pdf, None).unwrap();

        let link = workspace.converted_from(derivative.id).unwrap().unwrap();
        let formats = (link.document.id, link.source_format, link.target_format);
        assert_eq!(formats, (odt, Format::Odt, Format::Pdf));
    }

    #[test]
    fn converting_odt_to_docx_is_unavailable() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Carta.odt", &odt_paragraph("oi"));

        let result = workspace.convert(odt, Format::Docx, None);

        assert!(matches!(
            result,
            Err(Error::ConversionUnavailable(id, Format::Docx)) if id == odt
        ));
        assert!(!workspace.root().join("Carta.docx").exists());
    }

    #[test]
    fn converting_odt_to_pdf_leaves_the_original_untouched() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let bytes = odt_paragraph("oi");
        let odt = indexed(&workspace, "Carta.odt", &bytes);

        workspace.convert(odt, Format::Pdf, None).unwrap();

        assert_eq!(fs::read(workspace.root().join("Carta.odt")).unwrap(), bytes);
    }

    #[test]
    fn converting_empty_odt_to_pdf_writes_a_readable_pdf() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Vazio.odt", &odt(""));

        workspace.convert(odt, Format::Pdf, None).unwrap();

        let written = fs::read(workspace.root().join("Vazio.pdf")).unwrap();
        assert!(read_pdf(&written, None).is_ok());
    }

    #[test]
    fn converting_protected_odt_fails_with_unsupported_protection() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Secreto.odt", &protected_odt());

        let result = workspace.convert(odt, Format::Pdf, None);

        assert!(matches!(result, Err(Error::UnsupportedProtection(id)) if id == odt));
        assert!(!workspace.root().join("Secreto.pdf").exists());
    }

    #[test]
    fn converting_odt_cancelled_before_composing_publishes_nothing() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Carta.odt", &odt_paragraph("oi"));
        let control = Control::silent();
        control.cancel();

        let result = workspace.convert_with(odt, Format::Pdf, None, &control);

        assert!(matches!(result, Err(Error::ConversionCancelled(id)) if id == odt));
        assert!(!workspace.root().join("Carta.pdf").exists());
    }

    const LIBREOFFICE: &[u8] = include_bytes!("../../tests/fixtures/odt/libreoffice.odt");
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nresto";

    fn converted_text(workspace: &Workspace, id: Uuid, target: Format, file: &str) -> String {
        workspace.convert(id, target, None).unwrap();
        fs::read_to_string(workspace.root().join(file)).unwrap()
    }

    #[test]
    fn converting_odt_to_txt_keeps_the_text() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Relatorio.odt", LIBREOFFICE);

        let txt = converted_text(&workspace, odt, Format::Txt, "Relatorio.txt");

        assert!(txt.contains("Relatório"));
        assert!(txt.contains("Um texto com negrito, itálico e um link (https://exemplo.com/)."));
        assert!(txt.contains("Subitem"));
    }

    #[test]
    fn converting_odt_to_md_keeps_headings_lists_and_emphasis() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Relatorio.odt", LIBREOFFICE);

        let md = converted_text(&workspace, odt, Format::Md, "Relatorio.md");

        assert!(md.contains("# Relatório"));
        assert!(md.contains("## Lista"));
        assert!(md.contains("**negrito**"));
        assert!(md.contains("[link](https://exemplo.com/)"));
        assert!(md.contains("1. Primeiro\n   - Subitem\n2. Segundo"));
    }

    #[test]
    fn converting_odt_with_image_to_md_writes_assets_folder() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let body = r#"<text:p><draw:frame><draw:image xlink:href="Pictures/a.png"/><svg:desc>Logo</svg:desc></draw:frame></text:p>"#;
        let bytes = odt_with(body, "", &[("Pictures/a.png", PNG)]);
        let odt = indexed(&workspace, "Aula.odt", &bytes);

        let md = converted_text(&workspace, odt, Format::Md, "Aula.md");

        assert_eq!(md, "![Logo](Aula.assets/imagem-1.png)\n");
        let image = fs::read(workspace.root().join("Aula.assets/imagem-1.png")).unwrap();
        assert_eq!(image, PNG);
    }

    #[test]
    fn converting_invalid_odt_fails_with_read_failed() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        // A zip that passes the index but has no content.xml.
        let parts: &[(&str, &[u8])] = &[("mimetype", b"application/vnd.oasis.opendocument.text")];
        let broken = indexed(&workspace, "Quebrado.odt", &zip_of(parts));

        let result = workspace.convert(broken, Format::Md, None);

        assert!(matches!(result, Err(Error::ReadFailed(id)) if id == broken));
        assert!(!workspace.root().join("Quebrado.md").exists());
    }

    #[test]
    fn converting_odt_to_md_records_converted_to() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Carta.odt", &odt_paragraph("oi"));

        let derivative = workspace.convert(odt, Format::Md, None).unwrap();

        let link = workspace.converted_from(derivative.id).unwrap().unwrap();
        let formats = (link.document.id, link.source_format, link.target_format);
        assert_eq!(formats, (odt, Format::Odt, Format::Md));
    }

    #[test]
    fn converting_odt_above_layout_budget_fails_with_read_failed() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let body = "<text:p>x</text:p>".repeat(40_000);
        let odt = indexed(&workspace, "Grande.odt", &odt(&body));

        let result = workspace.convert(odt, Format::Txt, None);

        assert!(matches!(result, Err(Error::ReadFailed(id)) if id == odt));
        assert!(!workspace.root().join("Grande.txt").exists());
    }
}
