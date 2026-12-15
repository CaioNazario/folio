//! Content of the open workspace's documents, by id, for the Reader.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::image_files::ImageResolver;
use super::markdown::{MarkdownContent, markdown_display};
use super::odt::odt_display;
use super::rtf::rtf_display;
use super::{DISPLAY_TEXT_LIMIT, DisplayText, display_text};
use crate::documents::{Document, Format};
use crate::size_limit::MAX_DOCUMENT_BYTES;
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// The text of the TXT document `id`, cut past [`DISPLAY_TEXT_LIMIT`].
    pub fn text_content(&self, id: Uuid) -> Result<DisplayText> {
        let (_, file, full) = self.open_valid(id)?;
        display_text(file, DISPLAY_TEXT_LIMIT).map_err(|e| Error::io(&full, e))
    }

    /// The HTML of the Markdown document `id`, cut past
    /// [`DISPLAY_TEXT_LIMIT`], with its images resolved; an RTF or ODT document
    /// is read whole, up to [`MAX_DOCUMENT_BYTES`] (specs 15 and 16).
    pub fn markdown_content(&self, id: Uuid) -> Result<MarkdownContent> {
        let (doc, file, full) = self.open_valid(id)?;
        if doc.format == Format::Rtf {
            return rtf_display(file, &full, id.into(), MAX_DOCUMENT_BYTES);
        }
        if doc.format == Format::Odt {
            // `office-crypto` decrypts the Office container, not the ODF one.
            if doc.protected {
                return Err(Error::UnsupportedProtection(id));
            }
            return odt_display(file, &full, id.into(), MAX_DOCUMENT_BYTES);
        }
        let mut images = ImageResolver::new(self, &doc.path);
        let mut resolve = |url: &str| images.resolve(url);
        markdown_display(file, DISPLAY_TEXT_LIMIT, &mut resolve).map_err(|e| Error::io(&full, e))
    }

    /// The document `id` and its file, open for reading, as long as it is
    /// valid and still on disk.
    pub(crate) fn open_valid(&self, id: Uuid) -> Result<(Document, File, PathBuf)> {
        let doc = self.document(id)?;
        if !doc.valid {
            return Err(Error::InvalidDocument(id.into()));
        }
        let full = doc.path.resolve(self.root());
        let file = File::open(&full).map_err(|e| self.open_error(&doc, &full, e))?;
        Ok((doc, file, full))
    }

    /// A file gone from disk is a document not found: its directory is
    /// reconciled, so it becomes missing, and the stage says so (spec 05,
    /// "Quando a indexação roda"; spec 07, "Estados do palco").
    fn open_error(&self, doc: &Document, path: &Path, error: io::Error) -> Error {
        if error.kind() != io::ErrorKind::NotFound {
            return Error::io(path, error);
        }
        if let Err(failure) = self.reconcile_dir(doc.path.parent().as_ref()) {
            log::warn!("reconciling the directory of a missing document failed: {failure}");
        }
        Error::DocumentNotFound(doc.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::image_files::IMAGE_LIMIT;
    use crate::documents::test_docs::write_doc;
    use crate::paths::RelativePath;
    use crate::readers::test_docx::zip_of;
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
        let path = write_doc(workspace, path, content);
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn text_content_of_invalid_document_fails_with_invalid_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let binary = indexed(&workspace, "Binario.txt", b"\0\0\0dados");

        let result = workspace.text_content(binary);

        assert!(matches!(result, Err(Error::InvalidDocument(id)) if id == binary));
    }

    #[test]
    fn text_content_of_file_gone_from_disk_fails_with_document_not_found() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let gone = indexed(&workspace, "Nota.txt", b"texto");
        std::fs::remove_file(workspace.root().join("Nota.txt")).unwrap();

        let result = workspace.text_content(gone);

        assert!(matches!(result, Err(Error::DocumentNotFound(id)) if id == gone));
    }

    fn listed_names(workspace: &Workspace, dir: Option<&RelativePath>) -> Vec<String> {
        let documents = workspace.list_documents(dir).unwrap();
        documents.into_iter().map(|doc| doc.name).collect()
    }

    #[test]
    fn opening_missing_document_returns_not_found_and_marks_it_absent() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let gone = indexed(&workspace, "Nota.txt", b"texto");
        indexed(&workspace, "Fica.txt", b"texto");
        std::fs::remove_file(workspace.root().join("Nota.txt")).unwrap();

        let result = workspace.text_content(gone);

        assert!(matches!(result, Err(Error::DocumentNotFound(id)) if id == gone));
        assert_eq!(listed_names(&workspace, None), ["Fica.txt"]);
    }

    #[test]
    fn opening_missing_document_reconciles_its_directory() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let gone = indexed(&workspace, "Notas/Velha.txt", b"texto");
        std::fs::remove_file(workspace.root().join("Notas/Velha.txt")).unwrap();
        std::fs::write(workspace.root().join("Notas/Nova.txt"), b"texto").unwrap();

        _ = workspace.text_content(gone);

        let notas = RelativePath::from_bytes(b"Notas".to_vec()).unwrap();
        assert_eq!(listed_names(&workspace, Some(&notas)), ["Nova.txt"]);
    }

    #[test]
    fn opening_document_in_missing_directory_marks_it_absent() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let gone = indexed(&workspace, "Notas/Doc.txt", b"texto");
        std::fs::remove_dir_all(workspace.root().join("Notas")).unwrap();

        let result = workspace.text_content(gone);

        assert!(matches!(result, Err(Error::DocumentNotFound(id)) if id == gone));
        let notas = RelativePath::from_bytes(b"Notas".to_vec()).unwrap();
        assert!(listed_names(&workspace, Some(&notas)).is_empty());
    }

    #[test]
    fn rtf_content_of_invalid_rtf_is_invalid_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let fake = indexed(&workspace, "Carta.rtf", b"<html>{\\rtf1}</html>");

        let result = workspace.markdown_content(fake);

        assert!(matches!(result, Err(Error::InvalidDocument(id)) if id == fake));
    }

    #[test]
    fn odt_content_of_invalid_odt_is_invalid_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let fake = indexed(&workspace, "Falso.odt", b"nao e um zip");

        let result = workspace.markdown_content(fake);

        assert!(matches!(result, Err(Error::InvalidDocument(id)) if id == fake));
    }

    #[test]
    fn odt_content_of_broken_package_is_read_failed() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let mimetype = (
            "mimetype",
            "application/vnd.oasis.opendocument.text".as_bytes(),
        );
        let broken = indexed(&workspace, "Quebrado.odt", &zip_of(&[mimetype]));

        let result = workspace.markdown_content(broken);

        assert!(matches!(result, Err(Error::ReadFailed(id)) if id == broken));
    }

    #[test]
    fn protected_odt_content_is_unsupported_protection() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let manifest = br#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"><manifest:encryption-data manifest:checksum-type="SHA1/1K" manifest:checksum="x"/></manifest:file-entry></manifest:manifest>"#;
        let mimetype = "application/vnd.oasis.opendocument.text".as_bytes();
        let entries = [
            ("mimetype", mimetype),
            ("META-INF/manifest.xml", manifest.as_slice()),
            ("content.xml", b"cifrado"),
        ];
        let id = indexed(&workspace, "Protegido.odt", &zip_of(&entries));

        let result = workspace.markdown_content(id);

        assert!(matches!(result, Err(Error::UnsupportedProtection(doc)) if doc == id));
    }

    #[test]
    fn md_content_of_invalid_document_fails_with_invalid_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let binary = indexed(&workspace, "Imagem.md", b"\0\0PNG");

        let result = workspace.markdown_content(binary);

        assert!(matches!(result, Err(Error::InvalidDocument(id)) if id == binary));
    }

    /// A PNG signature followed by some bytes.
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nIHDR";

    fn html_of(workspace: &Workspace, markdown: &str) -> String {
        let doc = indexed(workspace, "Notas/Doc.md", markdown.as_bytes());
        workspace.markdown_content(doc).unwrap().html
    }

    #[test]
    fn md_image_inside_workspace_is_embedded_as_data_url() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Notas/img/g.png", PNG);

        let html = html_of(&workspace, "![gráfico](img/g.png)\n");

        let data = "data:image/png;base64,iVBORw0KGgpJSERS";
        assert!(
            html.contains(&format!(r#"<img src="{data}" alt="gráfico">"#)),
            "{html}"
        );
    }

    #[test]
    fn project_images_are_listed_in_their_subfolder_and_md_still_shows_them() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let md = indexed(&workspace, "Notas/Doc.md", b"![g](img/g.png)\n");
        indexed(&workspace, "Notas/img/g.png", PNG);
        let dir = RelativePath::from_bytes(b"Notas/img".to_vec()).unwrap();

        let listed = workspace.documents_inside(Some(&dir)).unwrap();

        let shown: Vec<_> = listed.iter().map(|d| (d.format, d.valid)).collect();
        assert_eq!(shown, [(crate::documents::Format::Png, true)]);
        let html = workspace.markdown_content(md).unwrap().html;
        assert!(html.contains("data:image/png;base64,"), "{html}");
    }

    #[test]
    fn md_image_with_unrecognized_content_becomes_placeholder() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Notas/falso.png", b"<html>nada</html>");

        let html = html_of(&workspace, "![um falso](falso.png)\n");

        assert!(
            html.contains(r#"<span data-folio-image="unsupported">um falso</span>"#),
            "{html}"
        );
    }

    #[test]
    fn md_missing_image_becomes_placeholder() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        let html = html_of(&workspace, "![sumiu](nao-existe.png)\n");

        assert!(
            html.contains(r#"<span data-folio-image="missing">sumiu</span>"#),
            "{html}"
        );
    }

    #[test]
    fn md_image_outside_workspace_becomes_placeholder() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        std::fs::write(env.home().join("fora.png"), PNG).unwrap();

        let html = html_of(&workspace, "![a](../../fora.png) ![b](/etc/x.png)\n");

        assert!(
            html.contains(r#"<span data-folio-image="outside">a</span>"#),
            "{html}"
        );
        assert!(
            html.contains(r#"<span data-folio-image="outside">b</span>"#),
            "{html}"
        );
    }

    #[test]
    fn md_remote_image_becomes_placeholder_with_link() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();

        let html = html_of(&workspace, "![logo](https://exemplo.org/logo.png)\n");

        let link = r#"<a href="https://exemplo.org/logo.png">https://exemplo.org/logo.png</a>"#;
        assert!(
            html.contains(&format!(
                r#"<span data-folio-image="remote">logo {link}</span>"#
            )),
            "{html}"
        );
    }

    /// A PNG of exactly `size` bytes.
    fn png_of_size(size: u64) -> Vec<u8> {
        let mut bytes = PNG.to_vec();
        bytes.resize(size as usize, 0);
        bytes
    }

    #[test]
    fn md_image_over_10_mb_becomes_placeholder() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(
            &workspace,
            "Notas/grande.png",
            &png_of_size(IMAGE_LIMIT + 1),
        );

        let html = html_of(&workspace, "![grande](grande.png)\n");

        assert!(html.contains(r#"<span data-folio-image="too-large">grande</span>"#));
    }

    #[test]
    fn md_images_past_50_mb_per_document_become_placeholders() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Notas/foto.png", &png_of_size(IMAGE_LIMIT));

        let html = html_of(&workspace, &"![foto](foto.png)\n\n".repeat(6));

        let embedded = html.matches("<img src=\"data:image/png").count();
        let refused = html
            .matches(r#"<span data-folio-image="too-large">foto</span>"#)
            .count();
        assert_eq!((embedded, refused), (5, 1));
    }

    /// An RTF saved by LibreOffice Writer 26.8 from a document with a
    /// heading, bold, a link, a bullet list, a 2×2 table and a PNG.
    const LIBREOFFICE_RTF: &[u8] = include_bytes!("../../tests/fixtures/rtf/libreoffice.rtf");

    #[test]
    fn libreoffice_rtf_fixture_reads_headings_list_table_image_and_link() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Amostra.rtf", LIBREOFFICE_RTF);

        let html = workspace.markdown_content(id).unwrap().html;

        let parts = [
            // LibreOffice writes its heading style with an explicit `\b`.
            r#"<h1 id="folio-h-relatório"><strong>Relatório</strong></h1>"#,
            "<strong>negrito</strong>",
            r#"<a href="https://exemplo.com/" rel="noopener noreferrer">link</a>"#,
            "<li>Primeiro</li>",
            "<td>d</td>",
            r#"<img src="data:image/png;base64,"#,
        ];
        let missing: Vec<_> = parts.iter().filter(|part| !html.contains(*part)).collect();
        assert!(missing.is_empty(), "missing {missing:?} in {html}");
    }

    /// An ODT saved by LibreOffice Writer from `relatorio.docx` (converted from
    /// it): headings, bold and italic, a link, a numbered list with a sublist,
    /// a 2×2 table and a PNG with alternative text.
    const LIBREOFFICE_ODT: &[u8] = include_bytes!("../../tests/fixtures/odt/libreoffice.odt");

    #[test]
    fn libreoffice_odt_fixture_reads_headings_list_table_image_and_link() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Amostra.odt", LIBREOFFICE_ODT);

        let html = workspace.markdown_content(id).unwrap().html;

        let parts = [
            r#"<h1 id="folio-h-relatório">Relatório</h1>"#,
            r#"<h2 id="folio-h-lista">Lista</h2>"#,
            "<strong>negrito</strong>",
            "<em>itálico</em>",
            r#"<a href="https://exemplo.com/" rel="noopener noreferrer">link</a>"#,
            "<ol>",
            "<li>Subitem</li>",
            "<th>Item</th>",
            "<td>Café</td>",
            r#"alt="Um ponto vermelho""#,
            r#"<img src="data:image/png;base64,"#,
        ];
        let missing: Vec<_> = parts.iter().filter(|part| !html.contains(*part)).collect();
        assert!(missing.is_empty(), "missing {missing:?} in {html}");
    }
}
