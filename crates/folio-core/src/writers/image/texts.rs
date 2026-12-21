//! The PNG text chunks that carry the title, author and date of a photo.

use crate::images::ExifTexts;

const TITLE: &str = "Title";
const AUTHOR: &str = "Author";
const CREATED: &str = "Creation Time";
const XMP: &str = "XML:com.adobe.xmp";

/// Adds the chunks for `texts` to `info`: `tEXt` when the text fits in
/// Latin-1, `iTXt` (UTF-8) otherwise. Absent texts add nothing.
pub(super) fn add_texts(info: &mut png::Info, texts: &ExifTexts) {
    add(info, TITLE, texts.title.as_deref());
    add(info, AUTHOR, texts.author.as_deref());
    add(info, CREATED, texts.created.as_deref());
}

fn add(info: &mut png::Info, keyword: &str, text: Option<&str>) {
    let Some(text) = text else {
        return;
    };
    let (keyword, text) = (keyword.to_string(), text.to_string());
    if text.chars().all(|c| u32::from(c) <= 0xff) {
        info.uncompressed_latin1_text
            .push(png::text_metadata::TEXtChunk::new(keyword, text));
    } else {
        info.utf8_text
            .push(png::text_metadata::ITXtChunk::new(keyword, text));
    }
}

/// Adds the XMP packet as the `iTXt` chunk the PNG standard reserves for
/// it; a packet that is not UTF-8 is left out.
pub(super) fn add_xmp(info: &mut png::Info, xmp: &[u8]) {
    let Ok(text) = std::str::from_utf8(xmp) else {
        return;
    };
    info.utf8_text.push(png::text_metadata::ITXtChunk::new(
        XMP.to_string(),
        text.to_string(),
    ));
}
