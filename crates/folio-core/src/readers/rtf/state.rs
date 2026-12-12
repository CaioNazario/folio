//! The state an RTF group carries (spec 15, "Tokens e grupos").

use super::info::{InfoDate, InfoText};

/// The destinations whose text is left out (spec 15, "Destinos ignorados").
pub const SKIPPED: [&str; 16] = [
    "nonesttables",
    "pntext",
    "listtext",
    "colortbl",
    "header",
    "headerl",
    "headerr",
    "headerf",
    "footer",
    "footerl",
    "footerr",
    "footerf",
    "footnote",
    "annotation",
    "nonshppict",
    "objdata",
];

/// The `\*` destinations Folio reads.
pub const KNOWN_STARRED: [&str; 7] = [
    "fldinst",
    "ud",
    "listtable",
    "listoverridetable",
    "pn",
    "picprop",
    "shppict",
];

/// Where the text of a group goes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Destination {
    #[default]
    Body,
    /// `\fonttbl`: read for the codepage of each font.
    FontTable,
    /// `\stylesheet`: read for the names of the styles.
    StyleSheet,
    /// `\listtable`.
    ListTable,
    /// `\listoverridetable`.
    ListOverrides,
    /// `\pict`: hex digits of a picture.
    Picture,
    /// `\picprop`: the properties of the picture.
    PictureProperties,
    /// `\sn` of a picture property: its name.
    PropertyName,
    /// `\sv` of a picture property: its value.
    PropertyValue,
    /// `\info`: the metadata.
    Info,
    /// A text field of `\info`.
    InfoText(InfoText),
    /// A date of `\info`.
    InfoDate(InfoDate),
    /// `\fldinst`: the instruction of a field.
    FieldInstruction,
    /// `\pn`: an old list number, its text left out.
    ListNumber,
    /// A group whose text is left out.
    Skipped,
}

/// Bold and italic (`\b`, `\i`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Emphasis {
    pub bold: bool,
    pub italic: bool,
}

/// What a group carries and restores when it ends.
#[derive(Debug, Clone)]
pub struct State {
    pub destination: Destination,
    /// The font of the text (`\fN`), or the font being declared in the
    /// font table.
    pub font: Option<i32>,
    /// The style being declared in the style sheet (`\sN`).
    pub style: Option<i32>,
    /// How many fallback characters follow a `\uN` (`\ucN`).
    pub uc: usize,
    /// The emphasis of the text.
    pub emphasis: Emphasis,
    /// How many fields the group is in.
    pub fields: usize,
    /// Where the text went before a `\upr`, for its `\ud` to go there.
    pub upr: Destination,
}

impl Default for State {
    fn default() -> Self {
        Self {
            destination: Destination::default(),
            font: None,
            style: None,
            uc: 1,
            emphasis: Emphasis::default(),
            fields: 0,
            upr: Destination::default(),
        }
    }
}
