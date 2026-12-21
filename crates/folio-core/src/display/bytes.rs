//! The bytes of PDF, DOCX and ODT documents for the Reader (spec 07,
//! "Exibição"; spec 16): pdf.js and docx-preview render them in the webview.
//! A protected DOCX is decrypted in memory; a protected PDF goes as it is,
//! since pdf.js asks for its password; an ODT goes as the PDF composed in
//! memory, empty for an ODT with no content, and nothing is written to disk.

use std::fs::File;
use std::path::Path;

use uuid::Uuid;

use crate::documents::{Document, Format};
use crate::images::check_image_limit;
use crate::readers::{check_inflated, package_bytes};
use crate::size_limit::{MAX_DOCUMENT_BYTES, read_capped};
use crate::workspace::Workspace;
use crate::writers::compose_odt_pdf;
use crate::{DocumentRef, Error, Result};

impl Workspace {
    /// The bytes of the PDF or DOCX document `id`, or the PDF composed from
    /// an ODT; `password` opens a protected DOCX.
    pub fn document_bytes(&self, id: Uuid, password: Option<&str>) -> Result<Vec<u8>> {
        let (doc, file, full) = self.open_valid(id)?;
        // The pixel limit comes before the byte limit (spec 13).
        check_image_limit(&full, doc.format)?;
        if doc.format == Format::Odt {
            refuse_protected_odt(&doc)?;
        }
        let limit = MAX_DOCUMENT_BYTES;
        reader_bytes(file, &full, doc.format, password, id.into(), limit)
    }
}

/// A protected ODT is not read: `office-crypto` decrypts the Office
/// container, not the ODF one.
pub(crate) fn refuse_protected_odt(doc: &Document) -> Result<()> {
    if doc.protected {
        return Err(Error::UnsupportedProtection(doc.id));
    }
    Ok(())
}

/// The bytes of `file`, open at `path`, the PDF, DOCX or ODT file of `doc`: a
/// protected DOCX is decrypted with `password`, an ODT is composed into a PDF.
pub(crate) fn reader_bytes(
    file: File,
    path: &Path,
    format: Format,
    password: Option<&str>,
    doc: DocumentRef,
    limit: u64,
) -> Result<Vec<u8>> {
    let bytes = read_capped(file, path, limit)?;
    if format == Format::Odt {
        return compose_odt_pdf(&bytes).map_err(|e| Error::read_document(doc, e));
    }
    if format != Format::Docx {
        return Ok(bytes);
    }
    let read_error = |e| Error::read_document(doc.clone(), e);
    let package = package_bytes(&bytes, password).map_err(read_error)?;
    check_inflated(&package, limit).map_err(read_error)?;
    Ok(package.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use crate::documents::test_docs::write_doc;
    use crate::images::test_images::{png, png_declaring};
    use crate::readers::read_docx;
    use crate::readers::test_docx::docx;
    use crate::readers::test_docx::zip_of;
    use crate::readers::test_odt::{odt, protected_odt};
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
        let path = write_doc(workspace, path, content);
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn document_bytes_of_unprotected_docx_are_the_file_bytes() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = docx("<w:p><w:r><w:t>Aberto</w:t></w:r></w:p>");
        let doc = indexed(&workspace, "Aberto.docx", &content);

        assert_eq!(workspace.document_bytes(doc, None).unwrap(), content);
    }

    /// Saved by LibreOffice with the password `folio`.
    const PROTECTED: &[u8] = include_bytes!("../../tests/fixtures/docx/protegido.docx");

    #[test]
    fn document_bytes_of_protected_docx_with_password_are_decrypted() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Contrato.docx", PROTECTED);

        let bytes = workspace.document_bytes(doc, Some("folio")).unwrap();

        // The decrypted package opens without a password.
        let opened = read_docx(&bytes, None).unwrap();
        assert_eq!(opened, read_docx(PROTECTED, Some("folio")).unwrap());
    }

    #[test]
    fn document_bytes_of_protected_docx_without_password_fails_with_password_required() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Contrato.docx", PROTECTED);

        let result = workspace.document_bytes(doc, None);

        assert!(matches!(result, Err(Error::PasswordRequired(id)) if id == doc));
    }

    #[test]
    fn document_bytes_of_protected_docx_with_wrong_password_fails_with_wrong_password() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Contrato.docx", PROTECTED);

        let result = workspace.document_bytes(doc, Some("errada"));

        assert!(matches!(result, Err(Error::WrongPassword(id)) if id == doc));
    }

    fn doc_ref() -> DocumentRef {
        DocumentRef::Workspace(Uuid::nil())
    }

    fn file_of(env: &TestEnv, name: &str, content: &[u8]) -> (File, std::path::PathBuf) {
        let path = env.home().join(name);
        std::fs::write(&path, content).unwrap();
        (File::open(&path).unwrap(), path)
    }

    #[test]
    fn reader_bytes_refuses_file_over_limit_without_reading() {
        let env = TestEnv::new();
        let (_, path) = file_of(&env, "Grande.pdf", b"%PDF-1.7 12345");
        // A write-only handle fails if read: only the size check can answer.
        let unreadable = std::fs::OpenOptions::new().write(true).open(&path).unwrap();

        let result = reader_bytes(unreadable, &path, Format::Pdf, None, doc_ref(), 10);

        assert!(matches!(result, Err(Error::TooLarge { limit: 10 })));
    }

    #[test]
    fn reader_bytes_accepts_file_at_limit() {
        let env = TestEnv::new();
        let content = b"%PDF-1.7 ok";
        let (file, path) = file_of(&env, "Justo.pdf", content);

        let bytes = reader_bytes(
            file,
            &path,
            Format::Pdf,
            None,
            doc_ref(),
            content.len() as u64,
        );

        assert_eq!(bytes.unwrap(), content);
    }

    #[test]
    fn reader_bytes_refuses_docx_that_inflates_past_limit() {
        let env = TestEnv::new();
        let zeros = vec![0u8; 1024 * 1024];
        let bomb = crate::readers::test_docx::docx_with("", &[("word/media/zeros.bin", &zeros)]);
        let (file, path) = file_of(&env, "Bomba.docx", &bomb);
        // The file is small: only what it inflates to is over the limit.
        let limit = 64 * 1024;
        assert!((bomb.len() as u64) < limit);

        let result = reader_bytes(file, &path, Format::Docx, None, doc_ref(), limit);

        assert!(matches!(result, Err(Error::ReadFailed(_))));
    }

    #[test]
    fn document_bytes_of_pdf_are_the_file_bytes() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = b"%PDF-1.7\n% protegido ou nao, quem pede a senha e o pdf.js\n".to_vec();
        let doc = indexed(&workspace, "Artigo.pdf", &content);

        assert_eq!(
            workspace.document_bytes(doc, Some("folio")).unwrap(),
            content
        );
    }

    #[test]
    fn document_bytes_of_image_are_the_file_bytes() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = png(3, 2);
        let doc = indexed(&workspace, "Logo.png", &content);

        assert_eq!(workspace.document_bytes(doc, None).unwrap(), content);
    }

    #[test]
    fn document_bytes_of_image_above_limit_fails_with_image_too_large() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Imensa.png", &png_declaring(50_000, 50_000));

        let result = workspace.document_bytes(doc, None);

        assert!(matches!(
            result,
            Err(Error::ImageTooLarge {
                max_megapixels: 100
            })
        ));
    }

    #[test]
    fn document_bytes_of_exactly_100_megapixels_png_are_returned() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = png_declaring(10_000, 10_000);
        let doc = indexed(&workspace, "Limite.png", &content);

        assert_eq!(workspace.document_bytes(doc, None).unwrap(), content);
    }

    /// The text of the PDF `pdf`, as the tests of the ODT composition read it.
    fn pdf_text(pdf: &[u8]) -> String {
        let glyphs = crate::readers::pdf_glyphs(pdf);
        glyphs.iter().map(|glyph| glyph.text.as_str()).collect()
    }

    #[test]
    fn document_bytes_of_odt_are_a_composed_pdf() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = odt("<text:p>Texto composto</text:p>");
        let doc = indexed(&workspace, "Carta.odt", &content);

        let bytes = workspace.document_bytes(doc, None).unwrap();

        assert!(bytes.starts_with(b"%PDF-"));
        assert_eq!(pdf_text(&bytes), "Texto composto");
    }

    #[test]
    fn document_bytes_of_empty_odt_are_empty() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Vazio.odt", &odt(""));

        let bytes = workspace.document_bytes(doc, None).unwrap();

        assert_eq!(bytes, Vec::<u8>::new());
    }

    #[test]
    fn document_bytes_of_protected_odt_fail_with_unsupported_protection() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Protegido.odt", &protected_odt());

        let result = workspace.document_bytes(doc, None);

        assert!(matches!(result, Err(Error::UnsupportedProtection(id)) if id == doc));
    }

    #[test]
    fn document_bytes_of_odt_past_size_limit_fail_with_too_large() {
        let env = TestEnv::new();
        let (_, path) = file_of(&env, "Grande.odt", &odt("<text:p>Texto</text:p>"));
        let file = File::open(&path).unwrap();

        let result = reader_bytes(file, &path, Format::Odt, None, doc_ref(), 10);

        assert!(matches!(result, Err(Error::TooLarge { limit: 10 })));
    }

    #[test]
    fn document_bytes_of_broken_odt_package_fail_with_read_failed() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let mimetype = "application/vnd.oasis.opendocument.text".as_bytes();
        let broken = indexed(
            &workspace,
            "Quebrado.odt",
            &zip_of(&[("mimetype", mimetype)]),
        );

        let result = workspace.document_bytes(broken, None);

        assert!(matches!(result, Err(Error::ReadFailed(id)) if id == broken));
    }

    fn files_under(dir: &Path) -> Vec<std::path::PathBuf> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            found.push(entry.path());
            if entry.path().is_dir() {
                found.extend(files_under(&entry.path()));
            }
        }
        found.sort();
        found
    }

    #[test]
    fn document_bytes_of_odt_create_no_derived_file() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Carta.odt", &odt("<text:p>Texto</text:p>"));
        let before = files_under(env.home());

        let bytes = workspace.document_bytes(doc, None).unwrap();

        assert!(bytes.starts_with(b"%PDF-"));
        assert_eq!(files_under(env.home()), before);
    }

    /// An ODT saved by LibreOffice Writer from `relatorio.docx` (converted from
    /// it): headings, bold and italic, a link, a numbered list with a sublist,
    /// a 2×2 table and a PNG with alternative text.
    const LIBREOFFICE_ODT: &[u8] = include_bytes!("../../tests/fixtures/odt/libreoffice.odt");

    #[test]
    fn libreoffice_odt_fixture_composes_headings_list_table_and_link() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Amostra.odt", LIBREOFFICE_ODT);

        let pdf = workspace.document_bytes(id, None).unwrap();

        let text = pdf_text(&pdf);
        assert!(text.starts_with("Relatório"), "heading in {text}");
        assert!(text.contains("1.Primeiro"), "list item in {text}");
        assert!(text.contains("•Subitem"), "sublist item in {text}");
        assert!(text.contains("Café"), "table cell in {text}");
        assert!(text.contains("e um link."), "link text in {text}");
    }
}
