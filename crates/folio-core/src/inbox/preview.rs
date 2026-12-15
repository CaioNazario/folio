//! A file of the inbox opened in the Reader as a preview (spec 09,
//! "Ações"): its content comes straight from the inbox folder, with no
//! index entry, recent or reading position.

use std::fs::File;
use std::path::{Path, PathBuf};

use super::move_in::inbox_file;
use crate::display::{
    DISPLAY_TEXT_LIMIT, DisplayText, MarkdownContent, display_text, markdown_display, odt_display,
    outside_workspace_image, reader_bytes, rtf_display,
};
use crate::documents::index::document_format;
use crate::documents::{Format, check_signature};
use crate::size_limit::MAX_DOCUMENT_BYTES;
use crate::{DocumentRef, Error, Result};

/// The text of the TXT file `file_name` of the inbox folder `inbox`.
pub fn inbox_text_content(inbox: &Path, file_name: &[u8]) -> Result<DisplayText> {
    let (_, file, path) = open_valid(inbox, file_name)?;
    display_text(file, DISPLAY_TEXT_LIMIT).map_err(|e| Error::io(&path, e))
}

/// The HTML of the Markdown file `file_name` of the inbox folder `inbox`,
/// cut past [`DISPLAY_TEXT_LIMIT`].
pub fn inbox_markdown_content(inbox: &Path, file_name: &[u8]) -> Result<MarkdownContent> {
    let (format, file, path) = open_valid(inbox, file_name)?;
    if format == Format::Rtf {
        let doc = DocumentRef::Inbox(path.clone());
        return rtf_display(file, &path, doc, MAX_DOCUMENT_BYTES);
    }
    if format == Format::Odt {
        let doc = DocumentRef::Inbox(path.clone());
        // The core cannot decrypt it: the signature decides, not the content.
        if check_signature(format, &path).protected {
            return Err(Error::ReadFailed(doc));
        }
        return odt_display(file, &path, doc, MAX_DOCUMENT_BYTES);
    }
    markdown_display(file, DISPLAY_TEXT_LIMIT, &mut outside_workspace_image)
        .map_err(|e| Error::io(&path, e))
}

/// The bytes of the PDF or DOCX file `file_name` of the inbox folder
/// `inbox`; `password` opens a protected DOCX.
pub fn inbox_document_bytes(
    inbox: &Path,
    file_name: &[u8],
    password: Option<&str>,
) -> Result<Vec<u8>> {
    let (format, file, path) = open_valid(inbox, file_name)?;
    reader_bytes(
        file,
        &path,
        format,
        password,
        DocumentRef::Inbox(path.clone()),
        MAX_DOCUMENT_BYTES,
    )
}

/// The file `file_name` of the inbox and its format, open for reading, as
/// long as its content matches the format.
fn open_valid(inbox: &Path, file_name: &[u8]) -> Result<(Format, File, PathBuf)> {
    let path = inbox_file(inbox, file_name)?;
    let format = document_format(path.file_name().unwrap_or_default());
    let Some(format) = format.filter(|format| check_signature(*format, &path).valid) else {
        return Err(Error::InvalidDocument(DocumentRef::Inbox(path)));
    };
    let file = File::open(&path).map_err(|e| Error::io(&path, e))?;
    Ok((format, file, path))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::readers::read_docx;
    use crate::readers::test_odt::{odt_styled, odt_with};
    use crate::workspace::InvalidName;
    use crate::workspace::test_env::TestEnv;

    #[test]
    fn inbox_text_content_returns_file_text() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Nota.txt"), "baixada agora").unwrap();

        let content = inbox_text_content(&inbox, b"Nota.txt").unwrap();

        assert_eq!(content.text, "baixada agora");
    }

    #[test]
    fn inbox_text_content_of_missing_file_fails_with_inbox_document_not_found() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");

        let result = inbox_text_content(&inbox, b"Sumiu.txt");

        let gone = inbox.join("Sumiu.txt");
        assert!(matches!(result, Err(Error::InboxDocumentNotFound(path)) if path == gone));
    }

    #[test]
    fn inbox_text_content_refuses_name_outside_folder() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");

        let result = inbox_text_content(&inbox, b"../segredo.txt");

        assert!(matches!(
            result,
            Err(Error::InvalidName(InvalidName::ContainsSlash))
        ));
    }

    #[test]
    fn inbox_text_content_of_invalid_file_fails_with_invalid_document() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Binario.txt"), b"\0\0\0dados").unwrap();

        let result = inbox_text_content(&inbox, b"Binario.txt");

        let binary = DocumentRef::Inbox(inbox.join("Binario.txt"));
        assert!(matches!(result, Err(Error::InvalidDocument(doc)) if doc == binary));
    }

    #[test]
    fn inbox_markdown_content_renders_html() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Leia.md"), "# Edital\n\n**prazo**\n").unwrap();

        let content = inbox_markdown_content(&inbox, b"Leia.md").unwrap();

        assert!(
            content.html.contains("<strong>prazo</strong>"),
            "{}",
            content.html
        );
    }

    /// The HTML `inbox_markdown_content` gives for `markdown`.
    fn inbox_html(markdown: &str) -> String {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Leia.md"), markdown).unwrap();
        inbox_markdown_content(&inbox, b"Leia.md").unwrap().html
    }

    #[test]
    fn inbox_markdown_remote_image_becomes_placeholder_with_link() {
        let html = inbox_html("![logo](https://exemplo.org/logo.png)\n");

        let link = r#"<a href="https://exemplo.org/logo.png">https://exemplo.org/logo.png</a>"#;
        let placeholder = format!(r#"<span data-folio-image="remote">logo {link}</span>"#);
        assert!(html.contains(&placeholder), "{html}");
    }

    #[test]
    fn inbox_markdown_local_image_becomes_outside_placeholder() {
        let html = inbox_html("![gráfico](g.png)\n");

        let placeholder = r#"<span data-folio-image="outside">gráfico</span>"#;
        assert!(html.contains(placeholder), "{html}");
    }

    #[test]
    fn inbox_document_bytes_of_pdf_are_the_file_bytes() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        let content = b"%PDF-1.7\n% recem-baixado\n".to_vec();
        fs::write(inbox.join("Artigo.pdf"), &content).unwrap();

        let bytes = inbox_document_bytes(&inbox, b"Artigo.pdf", None).unwrap();

        assert_eq!(bytes, content);
    }

    /// Saved by LibreOffice with the password `folio`.
    const PROTECTED: &[u8] = include_bytes!("../../tests/fixtures/docx/protegido.docx");

    #[test]
    fn inbox_document_bytes_of_protected_docx_without_password_fails_with_password_required() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Contrato.docx"), PROTECTED).unwrap();

        let result = inbox_document_bytes(&inbox, b"Contrato.docx", None);

        let contrato = DocumentRef::Inbox(inbox.join("Contrato.docx"));
        assert!(matches!(result, Err(Error::PasswordRequired(doc)) if doc == contrato));
    }

    #[test]
    fn inbox_document_bytes_of_protected_docx_with_password_are_decrypted() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Contrato.docx"), PROTECTED).unwrap();

        let bytes = inbox_document_bytes(&inbox, b"Contrato.docx", Some("folio")).unwrap();

        // The decrypted package opens without a password.
        let opened = read_docx(&bytes, None).unwrap();
        assert_eq!(opened, read_docx(PROTECTED, Some("folio")).unwrap());
    }

    #[test]
    fn inbox_preview_shows_rtf() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        fs::write(inbox.join("Carta.rtf"), br"{\rtf1 Ol\'e1, {\b mundo}\par}").unwrap();

        let content = inbox_markdown_content(&inbox, b"Carta.rtf").unwrap();

        assert_eq!(content.html, "<p>Olá, <strong>mundo</strong></p>\n");
    }

    #[test]
    fn inbox_preview_shows_odt() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        let body = r#"<text:p>Ol&#225;, <text:span text:style-name="B">mundo</text:span></text:p>"#;
        let bold = r#"<style:style style:name="B" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#;
        fs::write(inbox.join("Carta.odt"), odt_styled(bold, body)).unwrap();

        let content = inbox_markdown_content(&inbox, b"Carta.odt").unwrap();

        assert_eq!(content.html, "<p>Olá, <strong>mundo</strong></p>\n");
    }

    #[test]
    fn protected_inbox_odt_content_is_read_failed_without_reading_it() {
        let env = TestEnv::new();
        let inbox = env.dir("Downloads");
        let manifest = br#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"><manifest:encryption-data manifest:checksum-type="SHA1/1K" manifest:checksum="x"/></manifest:file-entry></manifest:manifest>"#;
        let parts = [("META-INF/manifest.xml", manifest.as_slice())];
        let readable = odt_with("<text:p>legivel</text:p>", "", &parts);
        fs::write(inbox.join("Cofre.odt"), readable).unwrap();

        let result = inbox_markdown_content(&inbox, b"Cofre.odt");

        let path = DocumentRef::Inbox(inbox.join("Cofre.odt"));
        assert!(matches!(result, Err(Error::ReadFailed(doc)) if doc == path));
    }
}
