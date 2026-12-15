//! RTF as safe HTML for the stage (spec 15, "Exibição"): the RTF model shown
//! as any other document model.

use std::fs::File;
use std::path::Path;

use super::markdown::MarkdownContent;
use super::model::model_display;
use crate::readers::read_rtf;
use crate::{DocumentRef, Result};

#[cfg(test)]
use super::image_files::IMAGE_LIMIT;
#[cfg(test)]
use super::markdown::{ImageOutcome, Unshown};
#[cfg(test)]
use super::model::model_html;
#[cfg(test)]
use crate::Error;
#[cfg(test)]
use crate::readers::ReadError;

/// The RTF in `file`, at `path`, as the content of the stage; a file over
/// `limit` bytes is not read.
pub fn rtf_display(
    file: File,
    path: &Path,
    doc: DocumentRef,
    limit: u64,
) -> Result<MarkdownContent> {
    model_display(file, path, doc, limit, read_rtf)
}

/// The HTML of the RTF `rtf`; the tests' way in, the stage goes by
/// `rtf_display`.
#[cfg(test)]
pub fn rtf_html(rtf: &[u8]) -> std::result::Result<String, ReadError> {
    Ok(model_html(&read_rtf(rtf)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::markdown::render_markdown;

    /// The HTML of the Markdown `markdown`, with no image found.
    fn markdown_html(markdown: &str) -> String {
        render_markdown(markdown, &mut |_| ImageOutcome::Placeholder {
            reason: Unshown::Missing,
            link: None,
        })
    }

    #[test]
    fn rtf_html_matches_markdown_html_for_the_same_blocks() {
        let rtf = concat!(
            r"{\rtf1{\stylesheet{\s1 heading 1;}}\pard\s1 Titulo\par",
            r#"\pard Um {\b forte}, {\i leve} e {\field{\*\fldinst HYPERLINK "https://x.org"}{\fldrslt um link}}.\par"#,
            r"\pard{\*\pn\pnlvlblt}item\par",
            r"\pard\trowd\cellx1\cellx2\intbl a\cell b\cell\row\trowd\cellx1\cellx2\intbl c\cell d\cell\row}",
        );
        let markdown = concat!(
            "# Titulo\n\nUm **forte**, *leve* e [um link](https://x.org).\n\n",
            "- item\n\n| a | b |\n|---|---|\n| c | d |\n",
        );

        assert_eq!(rtf_html(rtf.as_bytes()).unwrap(), markdown_html(markdown));
    }

    #[test]
    fn rtf_text_markup_is_escaped() {
        let html = rtf_html(br"{\rtf1 <script>alert(1)</script> **x** [a](b)\par}").unwrap();

        assert_eq!(
            html,
            "<p>&lt;script&gt;alert(1)&lt;/script&gt; **x** [a](b)</p>\n"
        );
    }

    /// An RTF with `count` PNG pictures of `size` bytes, alt `foto`.
    fn with_pictures(count: usize, size: usize) -> Vec<u8> {
        let mut png = b"\x89PNG\r\n\x1a\nIHDR".to_vec();
        png.resize(size, 0);
        let mut rtf = br"{\rtf1 ".to_vec();
        for _ in 0..count {
            let alt = r"{\*\picprop{\sp{\sn wzDescription}{\sv foto}}}";
            rtf.extend(format!(r"{{\pict{alt}\pngblip\bin{size} ").into_bytes());
            rtf.extend_from_slice(&png);
            rtf.push(b'}');
        }
        rtf.push(b'}');
        rtf
    }

    #[test]
    fn rtf_images_are_embedded_after_sanitizing_and_past_the_limits_become_too_large() {
        let html = rtf_html(&with_pictures(6, IMAGE_LIMIT as usize)).unwrap();

        let embedded = html.matches(r#"<img src="data:image/png;base64,"#).count();
        let refused = html
            .matches(r#"<span data-folio-image="too-large">foto</span>"#)
            .count();
        assert_eq!((embedded, refused), (5, 1));
    }

    #[test]
    fn rtf_over_128_mib_is_too_large() {
        let env = crate::workspace::test_env::TestEnv::new();
        let path = env.home().join("Grande.rtf");
        std::fs::write(&path, br"{\rtf1 texto grande}").unwrap();
        // A write-only handle fails if read: only the size check can answer.
        let unreadable = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        let doc = DocumentRef::Workspace(uuid::Uuid::nil());

        let result = rtf_display(unreadable, &path, doc, 10);

        assert!(matches!(result, Err(Error::TooLarge { limit: 10 })));
    }
}
