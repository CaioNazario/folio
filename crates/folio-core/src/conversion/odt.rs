//! ODT → PDF: the PDF the Reader composes, published as it is (spec 08).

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
    use crate::readers::test_odt::{odt, protected_odt};
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
        let path = write_doc(workspace, path, content);
        workspace.index_file(&path).unwrap().unwrap().id
    }

    fn odt_with(text: &str) -> Vec<u8> {
        odt(&format!("<text:p>{text}</text:p>"))
    }

    #[test]
    fn converting_odt_to_pdf_publishes_the_composed_pdf() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let bytes = odt_with("Olá, mundo");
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
        let odt = indexed(&workspace, "Carta.odt", &odt_with("oi"));

        let derivative = workspace.convert(odt, Format::Pdf, None).unwrap();

        let link = workspace.converted_from(derivative.id).unwrap().unwrap();
        let formats = (link.document.id, link.source_format, link.target_format);
        assert_eq!(formats, (odt, Format::Odt, Format::Pdf));
    }

    #[test]
    fn converting_odt_to_docx_is_unavailable() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = indexed(&workspace, "Carta.odt", &odt_with("oi"));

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
        let bytes = odt_with("oi");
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
        let odt = indexed(&workspace, "Carta.odt", &odt_with("oi"));
        let control = Control::silent();
        control.cancel();

        let result = workspace.convert_with(odt, Format::Pdf, None, &control);

        assert!(matches!(result, Err(Error::ConversionCancelled(id)) if id == odt));
        assert!(!workspace.root().join("Carta.pdf").exists());
    }
}
