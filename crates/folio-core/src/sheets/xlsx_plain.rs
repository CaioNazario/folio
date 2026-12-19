//! The package of an XLSX without its `styles.xml`, for when `calamine`
//! cannot read that part: the sheet then opens with its values only (spec 12,
//! "Aparência (XLSX)").

use std::io::{Cursor, Read, Seek};

use zip::{ZipArchive, ZipWriter};

use super::xlsx_package::{Package, folder_of, normalized, styles_path};

/// `bytes`, a ZIP package, with every part but the styles, copied as they
/// are compressed; none when it is not a package or has no styles to drop.
pub fn without_styles(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mut package = Package::new(&mut archive);
    let workbook = package.workbook_path()?;
    let styles = styles_path(folder_of(&workbook));
    package.index(&styles)?;
    copy_parts(&mut archive, &mut writer, &normalized(styles.as_bytes()))?;
    Some(writer.finish().ok()?.into_inner())
}

fn copy_parts<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    writer: &mut ZipWriter<Cursor<Vec<u8>>>,
    styles: &[u8],
) -> Option<()> {
    for index in 0..archive.len() {
        let part = archive.by_index_raw(index).ok()?;
        let name = normalized(part.name_raw());
        if name != styles {
            writer.raw_copy_file(part).ok()?;
        }
    }
    Some(())
}
