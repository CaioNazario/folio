//! The title and author of a PNG, from its text chunks (spec 13).

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// The `Title` and `Author` text of a PNG.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct PngText {
    pub title: Option<String>,
    pub author: Option<String>,
}

/// The text of the PNG at `path`; none when it has no readable header.
pub(crate) fn read_text(path: &Path) -> PngText {
    let Ok(file) = File::open(path) else {
        return PngText::default();
    };
    let Ok(reader) = png::Decoder::new(BufReader::new(file)).read_info() else {
        return PngText::default();
    };
    let info = reader.info();
    PngText {
        title: find(info, "Title"),
        author: find(info, "Author"),
    }
}

/// The first non-empty text under `keyword`, from `tEXt` or `iTXt`.
fn find(info: &png::Info, keyword: &str) -> Option<String> {
    let latin1 = info.uncompressed_latin1_text.iter();
    let latin1 = latin1
        .filter(|c| c.keyword == keyword)
        .map(|c| c.text.clone());
    let utf8 = info.utf8_text.iter();
    let utf8 = utf8
        .filter(|c| c.keyword == keyword)
        .filter_map(|c| c.get_text().ok());
    latin1
        .chain(utf8)
        .map(|text| text.trim().to_string())
        .find(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::images::test_images::{png, png_with_text, write};

    fn text(bytes: Vec<u8>) -> PngText {
        let dir = tempfile::tempdir().unwrap();
        read_text(&write(dir.path(), "a.png", &bytes))
    }

    #[test]
    fn png_title_and_author_come_from_text_chunks() {
        let bytes = png_with_text(2, 2, &[("Title", "Pôr do sol"), ("Author", "Ana")], &[]);

        let expected = PngText {
            title: Some("Pôr do sol".into()),
            author: Some("Ana".into()),
        };
        assert_eq!(text(bytes), expected);
    }

    #[test]
    fn png_title_comes_from_itxt_chunk() {
        let bytes = png_with_text(2, 2, &[], &[("Title", "夕焼け")]);

        assert_eq!(text(bytes).title, Some("夕焼け".into()));
    }

    #[test]
    fn png_without_text_chunks_has_no_title_or_author() {
        assert_eq!(text(png(2, 2)), PngText::default());
    }

    #[test]
    fn png_empty_title_is_ignored() {
        let bytes = png_with_text(2, 2, &[("Title", "  ")], &[]);

        assert_eq!(text(bytes).title, None);
    }
}
