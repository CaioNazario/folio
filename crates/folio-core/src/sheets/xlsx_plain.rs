//! The package of an XLSX without its `styles.xml`, for when `calamine`
//! cannot read that part: the sheet then opens with its values only (spec 12,
//! "Aparência (XLSX)").

use std::io::{Cursor, Read, Seek};

use zip::{ZipArchive, ZipWriter};

const STYLES: &str = "xl/styles.xml";

/// `bytes`, a ZIP package, with every part but `xl/styles.xml`, copied as they
/// are compressed; none when it is not a package.
pub fn without_styles(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    copy_parts(&mut archive, &mut writer)?;
    Some(writer.finish().ok()?.into_inner())
}

fn copy_parts<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    writer: &mut ZipWriter<Cursor<Vec<u8>>>,
) -> Option<()> {
    for index in 0..archive.len() {
        let part = archive.by_index_raw(index).ok()?;
        if part.name_raw() != STYLES.as_bytes() {
            writer.raw_copy_file(part).ok()?;
        }
    }
    Some(())
}
