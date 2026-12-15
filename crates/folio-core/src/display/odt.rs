//! ODT as safe HTML for the stage (spec 16, "Exibição"): the ODT model shown
//! as any other document model.

use std::fs::File;
use std::path::Path;

use super::markdown::MarkdownContent;
use super::model::model_display;
use crate::readers::read_odt;
use crate::{DocumentRef, Result};

#[cfg(test)]
use super::model::model_html;
#[cfg(test)]
use crate::readers::ReadError;

/// The ODT in `file`, at `path`, as the content of the stage; a file over
/// `limit` bytes is not read.
pub fn odt_display(
    file: File,
    path: &Path,
    doc: DocumentRef,
    limit: u64,
) -> Result<MarkdownContent> {
    model_display(file, path, doc, limit, read_odt)
}

/// The HTML of the ODT `odt`; the tests' way in, the stage goes by
/// `odt_display`.
#[cfg(test)]
pub fn odt_html(odt: &[u8]) -> std::result::Result<String, ReadError> {
    Ok(model_html(&read_odt(odt)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use crate::display::image_files::IMAGE_LIMIT;
    use crate::display::markdown::{ImageOutcome, Unshown, render_markdown};
    use crate::readers::test_odt::{odt, odt_styled, odt_with};

    /// The HTML of the Markdown `markdown`, with no image found.
    fn markdown_html(markdown: &str) -> String {
        render_markdown(markdown, &mut |_| ImageOutcome::Placeholder {
            reason: Unshown::Missing,
            link: None,
        })
    }

    #[test]
    fn odt_html_matches_markdown_html_for_the_same_blocks() {
        let body = concat!(
            r#"<text:h text:outline-level="1">Titulo</text:h>"#,
            r#"<text:p>Um <text:span text:style-name="B">forte</text:span>, <text:span text:style-name="I">leve</text:span> e <text:a xlink:href="https://x.org">um link</text:a>.</text:p>"#,
            "<text:list><text:list-item><text:p>item</text:p></text:list-item></text:list>",
            "<table:table><table:table-row><table:table-cell><text:p>a</text:p></table:table-cell><table:table-cell><text:p>b</text:p></table:table-cell></table:table-row>",
            "<table:table-row><table:table-cell><text:p>c</text:p></table:table-cell><table:table-cell><text:p>d</text:p></table:table-cell></table:table-row></table:table>",
        );
        let styles = concat!(
            r#"<style:style style:name="B" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#,
            r#"<style:style style:name="I" style:family="text"><style:text-properties fo:font-style="italic"/></style:style>"#,
        );
        let markdown = concat!(
            "# Titulo\n\nUm **forte**, *leve* e [um link](https://x.org).\n\n",
            "- item\n\n| a | b |\n|---|---|\n| c | d |\n",
        );

        let bytes = odt_styled(styles, body);

        assert_eq!(odt_html(&bytes).unwrap(), markdown_html(markdown));
    }

    #[test]
    fn odt_html_is_sanitized_like_markdown() {
        let body = concat!(
            "<text:p>&lt;script&gt;alert(1)&lt;/script&gt; ",
            r#"<text:a xlink:href="javascript:alert(1)">clique</text:a></text:p>"#,
        );
        let markdown = "&lt;script&gt;alert(1)&lt;/script&gt; [clique](javascript:alert(1))\n";

        let html = odt_html(&odt(body)).unwrap();

        assert!(!html.contains("<script"));
        assert!(!html.contains("javascript:"));
        assert_eq!(html, markdown_html(&markdown.replace("&lt;", "\\<")));
    }

    /// An ODT with `count` PNG pictures of `size` bytes, alt `foto`.
    fn with_pictures(count: usize, size: usize) -> Vec<u8> {
        let mut png = b"\x89PNG\r\n\x1a\nIHDR".to_vec();
        png.resize(size, 0);
        let names: Vec<String> = (0..count).map(|n| format!("Pictures/{n}.png")).collect();
        let body: String = names
            .iter()
            .map(|name| {
                format!(
                    r#"<text:p><draw:frame text:anchor-type="as-char"><draw:image xlink:href="{name}"/><svg:desc>foto</svg:desc></draw:frame></text:p>"#
                )
            })
            .collect();
        let parts: Vec<(&str, &[u8])> =
            names.iter().map(|n| (n.as_str(), png.as_slice())).collect();
        odt_with(&body, "", &parts)
    }

    #[test]
    fn odt_images_past_the_display_limits_become_placeholders() {
        let html = odt_html(&with_pictures(6, IMAGE_LIMIT as usize)).unwrap();

        let embedded = html.matches(r#"<img src="data:image/png;base64,"#).count();
        let refused = html
            .matches(r#"<span data-folio-image="too-large">foto</span>"#)
            .count();
        assert_eq!((embedded, refused), (5, 1));
    }

    #[test]
    fn odt_content_past_the_size_limit_is_too_large() {
        let env = crate::workspace::test_env::TestEnv::new();
        let path = env.home().join("Grande.odt");
        std::fs::write(&path, odt("<text:p>texto grande</text:p>")).unwrap();
        // A write-only handle fails if read: only the size check can answer.
        let unreadable = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        let doc = DocumentRef::Workspace(uuid::Uuid::nil());

        let result = odt_display(unreadable, &path, doc, 10);

        assert!(matches!(result, Err(Error::TooLarge { limit: 10 })));
    }
}
