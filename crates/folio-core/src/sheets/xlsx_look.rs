//! The appearance of an XLSX sheet, using the format IDs from `calamine`
//! and metadata from the ZIP package (spec 12, "Aparência (XLSX)").

use std::collections::{BTreeSet, HashMap};
use std::io::{Cursor, Read, Seek};

use zip::ZipArchive;

use super::CellStyle;
use super::xlsx_bags::FeatureBags;
use super::xlsx_layout::Layout;
use super::xlsx_package::{Package, folder_of, styles_path};
use super::xlsx_sheet::{sheet_id, target_of, targets_of};
use super::xlsx_styles::StyleSheet;
use super::xlsx_tables::{header_rows, rels_of, table_part_index};
use super::xlsx_xml::walk;

/// Presentation metadata and the palette used by the loaded cells.
#[derive(Default)]
pub struct SheetAppearance {
    pub palette: Vec<CellStyle>,
    pub layout: Layout,
    /// How many Excel tables the sheet has.
    pub tables: usize,
    pub header_rows: Vec<u32>,
    pub style_limit_exceeded: bool,
    stylesheet: Option<StyleSheet>,
    bags: FeatureBags,
    indexes: HashMap<usize, Option<u32>>,
    formatted_cells: u32,
    styled_default: bool,
}

/// The metadata and style definitions of sheet `number` (from 1).
pub fn read(bytes: &[u8], number: u32) -> Option<SheetAppearance> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    let mut package = Package::new(&mut archive);
    let workbook = package.workbook_path()?;
    let folder = folder_of(&workbook);
    let mut look = SheetAppearance::read_styles(&mut package, folder);
    let path = sheet_path(&mut package, &workbook, number)?;
    walk(package.part(&path)?, &mut look.layout).ok()?;
    let tables = read_tables(&mut package, &path, &look.layout.table_ids);
    look.tables = tables.len();
    look.header_rows = tables
        .into_iter()
        .flatten()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    Some(look)
}

impl SheetAppearance {
    fn read_styles<R: Read + Seek>(package: &mut Package<R>, folder: &str) -> Self {
        let stylesheet = package
            .part(&styles_path(folder))
            .and_then(|part| StyleSheet::read(part).ok());
        let bags = feature_bags(package, folder);
        let styled_default = stylesheet
            .as_ref()
            .and_then(|styles| styles.look(0, &bags))
            .is_some_and(|look| look != CellStyle::default());
        Self {
            stylesheet,
            bags,
            styled_default,
            ..Self::default()
        }
    }

    /// Counts formatted cells, including empty ones, and assigns a palette
    /// index only to cells that will appear in the grid.
    pub fn style_index(&mut self, format: usize, valued: bool, max_cells: u32) -> Option<u32> {
        let stylesheet = self.stylesheet.as_ref()?;
        if self.style_limit_exceeded || (format == 0 && !self.styled_default) {
            return None;
        }
        if self.formatted_cells == max_cells {
            self.style_limit_exceeded = true;
            self.palette.clear();
            return None;
        }
        self.formatted_cells += 1;
        if !valued {
            return None;
        }
        *self.indexes.entry(format).or_insert_with(|| {
            palette_index(&mut self.palette, stylesheet.look(format, &self.bags))
        })
    }
}

/// The feature property bags of the workbook in `folder`; none when it has
/// no bags, or they are broken.
fn feature_bags<R: Read + Seek>(package: &mut Package<R>, folder: &str) -> FeatureBags {
    let path = format!("{folder}featurePropertyBag/featurePropertyBag.xml");
    let part = package.part(&path);
    part.and_then(|part| FeatureBags::read(part).ok())
        .unwrap_or_default()
}

/// The header rows of each table of the sheet at `path`; a table that is
/// missing or broken is left out.
fn read_tables<R: Read + Seek>(
    package: &mut Package<R>,
    path: &str,
    ids: &[String],
) -> Vec<Vec<u32>> {
    let Some(targets) = package.part(&rels_of(path)).and_then(targets_of) else {
        return Vec::new();
    };
    let parts: BTreeSet<_> = ids
        .iter()
        .filter_map(|id| targets.get(id))
        .filter_map(|target| table_part_index(package, path, target))
        .collect();
    parts
        .into_iter()
        .filter_map(|index| header_rows(package.part_at(index)?).ok())
        .collect()
}

/// The path in the package of the sheet `number` of the workbook at
/// `workbook`.
fn sheet_path<R: Read + Seek>(
    package: &mut Package<R>,
    workbook: &str,
    number: u32,
) -> Option<String> {
    let id = sheet_id(package.part(workbook)?, number)?;
    let target = target_of(package.part(&rels_of(workbook))?, &id)?;
    Some(match target.strip_prefix('/') {
        Some(path) => path.to_string(),
        None => format!("{}{target}", folder_of(workbook)),
    })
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
