//! The control words of an RTF (spec 15): what each does to the reader.

use encoding_rs::Encoding;

use super::encoding::{charset, codepage, named_character};
use super::fields::Field;
use super::info::{InfoDate, InfoText};
use super::reader::Reader;
use super::state::{Destination, KNOWN_STARRED, SKIPPED};
use crate::readers::Numbered;

impl Reader<'_> {
    pub(super) fn word(&mut self, name: &str, param: Option<i32>) {
        if std::mem::take(&mut self.starred) && !KNOWN_STARRED.contains(&name) {
            self.state.destination = Destination::Skipped;
            return;
        }
        // `\upr` works in any destination, `\info` included.
        if name == "upr" {
            return self.upr();
        }
        if self.word_of_destination(name, param) {
            return;
        }
        let handled = self.destination_word(name, param)
            || self.paragraph_word(name, param)
            || self.table_word(name)
            || self.object_word(name)
            || self.character_word(name, param);
        if let Some(character) = named_character(name).filter(|_| !handled) {
            self.emit(&character.to_string());
        }
    }

    /// A word read by the destination it is in, rather than by the body.
    fn word_of_destination(&mut self, name: &str, param: Option<i32>) -> bool {
        match self.state.destination {
            Destination::Skipped => return name != "ud",
            Destination::FieldInstruction => return true,
            Destination::Info => self.info_word(name, param),
            Destination::InfoDate(date) => self.info.date_part(date, name, param),
            Destination::ListTable => self.lists.table_word(name, param),
            Destination::ListOverrides => self.lists.override_word(name, param),
            _ => return false,
        }
        true
    }

    /// A word that starts a destination or declares a font or a style.
    fn destination_word(&mut self, name: &str, param: Option<i32>) -> bool {
        match name {
            "*" => self.starred = true,
            "fonttbl" => self.state.destination = Destination::FontTable,
            "stylesheet" => self.state.destination = Destination::StyleSheet,
            "listtable" => self.state.destination = Destination::ListTable,
            "info" => self.state.destination = Destination::Info,
            "pn" => self.state.destination = Destination::ListNumber,
            "listoverridetable" => self.state.destination = Destination::ListOverrides,
            "ud" => self.state.destination = self.state.upr,
            name if SKIPPED.contains(&name) => self.state.destination = Destination::Skipped,
            "f" => self.state.font = param,
            "fcharset" => self.font_encoding(param.and_then(charset)),
            "cpg" => self.font_encoding(param.map(codepage)),
            _ => return false,
        }
        true
    }

    /// A word about pictures and fields.
    fn object_word(&mut self, name: &str) -> bool {
        match name {
            "pict" => self.start_picture(),
            "field" => self.start_field(),
            "fldinst" => self.state.destination = Destination::FieldInstruction,
            "fldrslt" => self.field_result(),
            "picprop" => self.state.destination = Destination::PictureProperties,
            "sn" => self.state.destination = Destination::PropertyName,
            "sv" => self.state.destination = Destination::PropertyValue,
            "sp" => self.picture.property.clear(),
            "pngblip" | "jpegblip" => self.picture.kind(name),
            _ => return false,
        }
        true
    }

    /// A word about paragraphs.
    fn paragraph_word(&mut self, name: &str, param: Option<i32>) -> bool {
        match name {
            "par" => self.document.end_paragraph(),
            "line" if self.in_body() => self.document.line_break(),
            "page" if self.in_body() => self.document.page_break(),
            "pard" => self.pard(),
            "ls" => self.list_item(Some(param.unwrap_or(0)), self.list_item.1),
            "ilvl" => self.list_item(self.list_item.0, ilvl(param)),
            "outlinelevel" => self.document.heading = heading_level(param),
            "s" => self.style(param),
            "pnlvlblt" => self.document.list = Some(first_level(false)),
            "pnlvlbody" => self.document.list = Some(first_level(true)),
            _ => return false,
        }
        true
    }

    /// A word about tables.
    fn table_word(&mut self, name: &str) -> bool {
        match name {
            "intbl" => self.document.in_table = true,
            "cell" => self.document.end_cell(),
            "nestcell" => self.document.end_paragraph(),
            "row" => self.document.end_row(),
            "trowd" => self.document.table.define_row(),
            "clmrg" | "clvmrg" => self.document.table.merge_next(),
            "cellx" => self.document.table.define_cell(),
            _ => return false,
        }
        true
    }

    /// A word about characters and their codepages.
    fn character_word(&mut self, name: &str, param: Option<i32>) -> bool {
        match name {
            "ansicpg" => self.encoding = codepage(param.unwrap_or(1252)),
            "mac" => self.encoding = codepage(10000),
            "u" => self.unicode(param.unwrap_or(0)),
            "tab" => self.emit(" "),
            "uc" => self.state.uc = uc_count(param),
            "b" => self.state.emphasis.bold = param != Some(0),
            "i" => self.state.emphasis.italic = param != Some(0),
            "plain" => self.state.emphasis = Default::default(),
            _ => return false,
        }
        true
    }

    /// A word of `\info`: a field starts, or the page count.
    fn info_word(&mut self, name: &str, param: Option<i32>) {
        let destination = match name {
            "creatim" => Destination::InfoDate(InfoDate::Created),
            "revtim" => Destination::InfoDate(InfoDate::Modified),
            "nofpages" => return self.info.pages(param),
            name => match InfoText::of(name) {
                Some(field) => Destination::InfoText(field),
                None => return,
            },
        };
        self.state.destination = destination;
    }

    fn in_body(&self) -> bool {
        self.state.destination == Destination::Body
    }

    /// `\field`: a field starts.
    fn start_field(&mut self) {
        self.fields.push(Field::default());
        self.state.fields = self.fields.len();
    }

    /// `\fldrslt`: the text of the field, inside its link if it has one.
    fn field_result(&mut self) {
        let Some(field) = self.fields.last_mut() else {
            return;
        };
        if let Some(target) = field.target() {
            field.link = true;
            self.document.start_link(target);
        }
    }

    /// `\pict`: a picture starts.
    fn start_picture(&mut self) {
        self.picture = Default::default();
        self.state.destination = Destination::Picture;
    }

    /// `\pard`: the paragraph properties back to their defaults.
    fn pard(&mut self) {
        self.document.heading = None;
        self.document.in_table = false;
        self.list_item(None, 0);
    }

    /// The list item the paragraph is: `\lsN` and `\ilvlN`.
    fn list_item(&mut self, ls: Option<i32>, level: u8) {
        self.list_item = (ls, level);
        self.document.list = ls.map(|ls| self.lists.numbered(ls, level));
    }

    /// `\sN`: the style being declared, or the style of the paragraph.
    fn style(&mut self, style: Option<i32>) {
        if self.state.destination == Destination::StyleSheet {
            return self.state.style = style;
        }
        let name = style.and_then(|style| self.styles.get(&style));
        self.document.heading = name.and_then(|name| style_heading(name));
    }
    /// `\upr`: its ANSI text is left out, its `\ud` is read.
    fn upr(&mut self) {
        self.state.upr = self.state.destination;
        self.state.destination = Destination::Skipped;
    }
    /// `\uN`: the character N, then its fallback is dropped. A high
    /// surrogate waits for the low one that follows it.
    fn unicode(&mut self, code: i32) {
        let code = u32::try_from(if code < 0 { code + 65536 } else { code }).unwrap_or(0);
        self.skip = self.state.uc;
        if (0xD800..0xDC00).contains(&code) {
            self.emit("");
            self.high = Some(code);
            return;
        }
        let code = match self.high.take() {
            Some(high) if (0xDC00..0xE000).contains(&code) => {
                0x10000 + ((high - 0xD800) << 10) + (code - 0xDC00)
            }
            Some(_) => return self.emit_after_lone_high(code),
            None => code,
        };
        self.emit(&char_of(code).to_string());
    }
    fn emit_after_lone_high(&mut self, code: u32) {
        self.emit(&format!("\u{FFFD}{}", char_of(code)));
    }
    pub(super) fn style_name(&mut self, text: &str) {
        if let Some(style) = self.state.style {
            self.styles.entry(style).or_default().push_str(text);
        }
    }
    /// The codepage of the font being declared.
    fn font_encoding(&mut self, encoding: Option<&'static Encoding>) {
        let font = self
            .state
            .font
            .filter(|_| self.state.destination == Destination::FontTable);
        if let (Some(font), Some(encoding)) = (font, encoding) {
            self.fonts.insert(font, encoding);
        }
    }
}

/// The first level of a list of the old kind (`\pnlvlblt`, `\pnlvlbody`).
fn first_level(ordered: bool) -> Numbered {
    Numbered { level: 0, ordered }
}

/// The level of `\ilvlN`, from 0 to 8.
fn ilvl(param: Option<i32>) -> u8 {
    param.and_then(|n| u8::try_from(n).ok()).unwrap_or(0).min(8)
}

/// The count of `\ucN`: N from 0 to 10, or else 1.
fn uc_count(param: Option<i32>) -> usize {
    let count = param.and_then(|n| usize::try_from(n).ok());
    count.filter(|n| *n <= 10).unwrap_or(1)
}

/// The character `code`; a surrogate or a value past Unicode is `�`.
fn char_of(code: u32) -> char {
    char::from_u32(code).unwrap_or('\u{FFFD}')
}

/// The heading level of `\outlinelevelN`: N + 1, for N from 0 to 5.
fn heading_level(outline: Option<i32>) -> Option<u8> {
    let outline = u8::try_from(outline?).ok()?;
    (outline <= 5).then_some(outline + 1)
}

/// The heading level of a style named `heading 1` to `heading 6`.
fn style_heading(name: &str) -> Option<u8> {
    let name = name.trim().trim_end_matches(';').trim().to_lowercase();
    let level: u8 = name.strip_prefix("heading ")?.parse().ok()?;
    (1..=6).contains(&level).then_some(level)
}
