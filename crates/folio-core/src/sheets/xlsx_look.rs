//! The look of the cells of an XLSX sheet, read from the package apart from
//! `calamine`, which gives only the values (spec 12, "Aparência (XLSX)").

use std::collections::{BTreeMap, HashMap};
use std::io::{BufReader, Cursor, Read, Seek};

use zip::ZipArchive;
use zip::read::ZipFile;

use super::CellStyle;
use super::xlsx_bags::FeatureBags;
use super::xlsx_sheet::{cell_formats, sheet_id, target_of};
use super::xlsx_styles::StyleSheet;

/// The styles of a sheet and which cell has which, by row and column from 0.
#[derive(Debug, Default)]
pub struct SheetStyles {
    pub palette: Vec<CellStyle>,
    pub cells: BTreeMap<(u32, u32), u32>,
}

/// The look of the sheet `number` (from 1) of the XLSX in `bytes`; none when
/// the package does not give it.
pub fn read(bytes: &[u8], number: u32) -> Option<SheetStyles> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    let styles = StyleSheet::read(part(&mut archive, "xl/styles.xml")?).ok()?;
    let bags = feature_bags(&mut archive);
    let path = sheet_path(&mut archive, number)?;
    let formats = cell_formats(part(&mut archive, &path)?).ok()?;
    Some(resolve(&styles, &bags, formats))
}

/// The part `name` of `archive`, read forward.
fn part<'a, R: Read + Seek>(
    archive: &'a mut ZipArchive<R>,
    name: &str,
) -> Option<BufReader<ZipFile<'a, R>>> {
    archive.by_name(name).ok().map(BufReader::new)
}

/// The feature property bags of the package; none when it has no bags, or
/// they are broken.
fn feature_bags<R: Read + Seek>(archive: &mut ZipArchive<R>) -> FeatureBags {
    let part = part(archive, "xl/featurePropertyBag/featurePropertyBag.xml");
    part.and_then(|part| FeatureBags::read(part).ok())
        .unwrap_or_default()
}

/// The path in the package of the sheet `number`.
fn sheet_path<R: Read + Seek>(archive: &mut ZipArchive<R>, number: u32) -> Option<String> {
    let id = sheet_id(part(archive, "xl/workbook.xml")?, number)?;
    let rels = part(archive, "xl/_rels/workbook.xml.rels")?;
    let target = target_of(rels, &id)?;
    Some(match target.strip_prefix('/') {
        Some(absolute) => absolute.to_string(),
        None => format!("xl/{target}"),
    })
}

/// `formats` with each cell format turned into an index of the palette, the
/// same for the formats that look alike; a cell of the default look has none.
fn resolve(
    styles: &StyleSheet,
    bags: &FeatureBags,
    mut formats: BTreeMap<(u32, u32), u32>,
) -> SheetStyles {
    let mut palette = Vec::new();
    let mut indexes: HashMap<u32, Option<u32>> = HashMap::new();
    formats.retain(|_, format| {
        let index = *indexes
            .entry(*format)
            .or_insert_with(|| palette_index(&mut palette, styles.look(*format as usize, bags)));
        index.map(|index| *format = index).is_some()
    });
    SheetStyles {
        palette,
        cells: formats,
    }
}

/// The place of `look` in `palette`, which it joins when it is new; none for
/// the default look, or no look.
fn palette_index(palette: &mut Vec<CellStyle>, look: Option<CellStyle>) -> Option<u32> {
    let look = look.filter(|look| *look != CellStyle::default())?;
    let at = palette
        .iter()
        .position(|known| *known == look)
        .unwrap_or_else(|| {
            palette.push(look);
            palette.len() - 1
        });
    u32::try_from(at).ok()
}
