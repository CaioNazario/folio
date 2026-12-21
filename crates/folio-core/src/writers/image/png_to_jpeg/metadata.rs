//! The metadata of a PNG that a JPEG can keep (spec 08, "Metadados de
//! imagem"): the `eXIf` chunk, the color profile, the XMP and the texts.

use crate::images::{ExifTexts, exif_date};

/// What a PNG carries besides its pixels.
#[derive(Debug, Default)]
pub(in crate::writers::image) struct PngMetadata {
    pub exif: Option<Vec<u8>>,
    pub icc: Option<Vec<u8>>,
    pub texts: ExifTexts,
    pub xmp: Option<Vec<u8>>,
    pub density: Option<png::PixelDimensions>,
}

/// The metadata of the PNG whose `info` the decoder has read to the end.
pub(in crate::writers::image) fn read_metadata(info: &png::Info) -> PngMetadata {
    PngMetadata {
        exif: info.exif_metadata.as_ref().map(|e| e.to_vec()),
        icc: info.icc_profile.as_ref().map(|p| p.to_vec()),
        texts: texts_of(info),
        xmp: xmp_of(info),
        density: info.pixel_dims,
    }
}

/// The title, author and creation time of the text chunks.
fn texts_of(info: &png::Info) -> ExifTexts {
    let pairs = text_pairs(info);
    let find = |keyword: &str| {
        let found = pairs.iter().find(|(key, _)| key == keyword);
        let text = found.map(|(_, text)| text.trim().to_string());
        text.filter(|text| !text.is_empty())
    };
    ExifTexts {
        title: find("Title"),
        author: find("Author"),
        created: find("Creation Time").filter(|text| exif_date(text).is_some()),
    }
}

/// Every text chunk as (keyword, text); unreadable ones are skipped.
fn text_pairs(info: &png::Info) -> Vec<(String, String)> {
    let plain = info.uncompressed_latin1_text.iter();
    let mut pairs: Vec<_> = plain.map(|c| (c.keyword.clone(), c.text.clone())).collect();
    for chunk in &info.compressed_latin1_text {
        pairs.extend(chunk.get_text().map(|text| (chunk.keyword.clone(), text)));
    }
    for chunk in &info.utf8_text {
        pairs.extend(chunk.get_text().map(|text| (chunk.keyword.clone(), text)));
    }
    pairs
}

/// The XMP packet of the `XML:com.adobe.xmp` text chunk.
fn xmp_of(info: &png::Info) -> Option<Vec<u8>> {
    let pairs = text_pairs(info);
    let found = pairs
        .into_iter()
        .find(|(key, _)| key == "XML:com.adobe.xmp");
    found.map(|(_, text)| text.into_bytes())
}
