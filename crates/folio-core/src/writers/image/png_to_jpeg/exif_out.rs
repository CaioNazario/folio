//! A minimal EXIF segment built from the texts of a PNG.

use std::io::Cursor;

use exif::experimental::Writer;
use exif::{Field, In, Tag, Value};

use crate::images::{ExifTexts, exif_date};

/// The TIFF structure with the title, author and date of `texts`; none when
/// there is nothing to say.
pub(in crate::writers::image) fn exif_from_texts(texts: &ExifTexts) -> Option<Vec<u8>> {
    let created = texts.created.as_deref().and_then(exif_date);
    let wanted = [
        (Tag::ImageDescription, texts.title.clone()),
        (Tag::Artist, texts.author.clone()),
        (Tag::DateTimeOriginal, created),
    ];
    let fields: Vec<Field> = wanted
        .into_iter()
        .filter_map(|(tag, text)| Some(ascii_field(tag, text?)))
        .collect();
    write_tiff(&fields)
}

fn ascii_field(tag: Tag, text: String) -> Field {
    Field {
        tag,
        ifd_num: In::PRIMARY,
        value: Value::Ascii(vec![text.into_bytes()]),
    }
}

fn write_tiff(fields: &[Field]) -> Option<Vec<u8>> {
    if fields.is_empty() {
        return None;
    }
    let mut writer = Writer::new();
    fields.iter().for_each(|field| writer.push_field(field));
    let mut out = Cursor::new(Vec::new());
    writer.write(&mut out, true).ok()?;
    Some(out.into_inner())
}
