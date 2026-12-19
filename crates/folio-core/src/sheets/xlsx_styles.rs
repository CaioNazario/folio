//! The fonts and cell formats of an XLSX `styles.xml` (spec 12, "Aparência
//! (XLSX)").

use std::io::BufRead;

use quick_xml::events::BytesStart;

use super::xlsx_bags::FeatureBags;
use super::xlsx_xml::{Broken, Visitor, attribute, walk};
use super::{CellAlign, CellStyle};

/// The most fonts, and the most cell formats, a `styles.xml` may have.
const MAX_ENTRIES: usize = 65_536;
/// The sizes of a font that Excel takes, in points; others are ignored.
const MIN_SIZE: f32 = 1.0;
const MAX_SIZE: f32 = 409.0;

/// The fonts and the cell formats of a workbook.
#[derive(Debug, Default)]
pub struct StyleSheet {
    fonts: Vec<Font>,
    formats: Vec<Format>,
    section: Section,
}

#[derive(Debug, Default)]
struct Font {
    bold: bool,
    italic: bool,
    size: Option<f32>,
}

#[derive(Debug, Default)]
struct Format {
    font: usize,
    align: Option<CellAlign>,
    /// The complement of the cell format, `i` in the list of the bags.
    complement: Option<usize>,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
enum Section {
    #[default]
    Other,
    Fonts,
    Formats,
}

impl StyleSheet {
    /// Reads `styles.xml` from `source`.
    pub fn read(source: impl BufRead) -> Result<Self, Broken> {
        let mut sheet = Self::default();
        walk(source, &mut sheet)?;
        Ok(sheet)
    }

    /// The look of the cell format `index`, if there is one; `bags` tell
    /// whether it is a check box.
    pub fn look(&self, index: usize, bags: &FeatureBags) -> Option<CellStyle> {
        let format = self.formats.get(index)?;
        let font = self.fonts.get(format.font)?;
        Some(CellStyle {
            bold: font.bold,
            italic: font.italic,
            size: self.relative_size(font),
            align: format.align,
            checkbox: format.complement.is_some_and(|i| bags.is_checkbox(i)),
        })
    }
}

impl Visitor for StyleSheet {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        match (self.section, element.local_name().as_ref()) {
            (_, "fonts") => self.section = Section::Fonts,
            (_, "cellXfs") => self.section = Section::Formats,
            (Section::Fonts, "font") => self.fonts.push(Font::default()),
            (Section::Fonts, "b") => self.set_flag(element, |font| &mut font.bold),
            (Section::Fonts, "sz") => self.set_size(element),
            (Section::Fonts, "i") => self.set_flag(element, |font| &mut font.italic),
            (Section::Formats, "xfComplement") => self.set_complement(element),
            (Section::Formats, "alignment") => self.set_align(element),
            (Section::Formats, "xf") => self.formats.push(format_of(element)),
            _ => {}
        }
        match self.fonts.len().max(self.formats.len()) > MAX_ENTRIES {
            true => Err(Broken),
            false => Ok(()),
        }
    }

    fn close(&mut self, name: &str) {
        if name == "fonts" || name == "cellXfs" {
            self.section = Section::Other;
        }
    }
}

impl StyleSheet {
    /// The size of `font` over the size of the default font, the first one;
    /// none when it is the same.
    fn relative_size(&self, font: &Font) -> Option<f32> {
        let default = self.fonts.first()?.size.filter(|size| *size > 0.0)?;
        font.size
            .map(|size| size / default)
            .filter(|ratio| *ratio != 1.0)
    }

    fn set_complement(&mut self, element: &BytesStart) {
        let index = attribute(element, "i").and_then(|i| i.parse().ok());
        if let Some(format) = self.formats.last_mut() {
            format.complement = index;
        }
    }

    fn set_align(&mut self, element: &BytesStart) {
        let align = match attribute(element, "horizontal").as_deref() {
            Some("left") => Some(CellAlign::Left),
            Some("center") => Some(CellAlign::Center),
            Some("right") => Some(CellAlign::Right),
            _ => None,
        };
        if let Some(format) = self.formats.last_mut() {
            format.align = align;
        }
    }

    fn set_size(&mut self, element: &BytesStart) {
        let size = attribute(element, "val").and_then(|v| v.parse::<f32>().ok());
        let size = size.filter(|size| (MIN_SIZE..=MAX_SIZE).contains(size));
        if let Some(font) = self.fonts.last_mut() {
            font.size = size;
        }
    }

    /// Sets the flag of the last font that `field` picks, from the `val` of
    /// `element` (on when it has none).
    fn set_flag(&mut self, element: &BytesStart, field: fn(&mut Font) -> &mut bool) {
        let on = attribute(element, "val").is_none_or(|v| v != "0" && v != "false");
        if let Some(font) = self.fonts.last_mut() {
            *field(font) = on;
        }
    }
}

fn format_of(element: &BytesStart) -> Format {
    let font = attribute(element, "fontId").and_then(|id| id.parse().ok());
    Format {
        font: font.unwrap_or(0),
        align: None,
        complement: None,
    }
}
