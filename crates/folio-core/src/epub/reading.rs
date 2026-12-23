//! The reading preferences of EPUB (spec 14, "Preferências de leitura"):
//! global, kept in the global database under `epub.reading`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Result;
use crate::db::GlobalDb;

/// How reflowable chapters are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EpubReading {
    pub flow: Flow,
    pub style: ReadingStyle,
    /// The size of the text, in percent: 80 to 200, in steps of 10.
    pub font_size: u32,
    pub font_family: FontFamily,
    pub line_height: LineHeight,
    pub text_width: TextWidth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Flow {
    Paginated,
    Scrolled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReadingStyle {
    Book,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FontFamily {
    Book,
    Serif,
    Sans,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LineHeight {
    Compact,
    Normal,
    Relaxed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TextWidth {
    Narrow,
    Medium,
    Wide,
}

impl GlobalDb {
    /// The stored reading preferences; the defaults when none is stored or
    /// the stored one cannot be read.
    pub fn epub_reading(&self) -> Result<EpubReading> {
        let stored = self.preference(KEY)?;
        let reading = stored.and_then(|value| serde_json::from_value(value).ok());
        Ok(reading.filter(EpubReading::is_valid).unwrap_or_default())
    }

    /// Stores the reading preferences.
    pub fn set_epub_reading(&self, reading: EpubReading) -> Result<()> {
        self.set_preference(KEY, &serde_json::json!(reading))
    }
}

const KEY: &str = "epub.reading";

impl EpubReading {
    /// The font size is within its range and steps.
    fn is_valid(&self) -> bool {
        (80..=200).contains(&self.font_size) && self.font_size.is_multiple_of(10)
    }
}

impl Default for EpubReading {
    /// The Folio's reading font, paginated, at 100%.
    fn default() -> Self {
        Self {
            flow: Flow::Paginated,
            style: ReadingStyle::Custom,
            font_size: 100,
            font_family: FontFamily::Serif,
            line_height: LineHeight::Normal,
            text_width: TextWidth::Medium,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::*;
    use crate::testing::{ManualClock, SequentialIds};

    fn open(dir: &tempfile::TempDir) -> GlobalDb {
        let clock = Arc::new(ManualClock::at(1_000));
        let ids = Arc::new(SequentialIds::default());
        GlobalDb::open(&dir.path().join("folio.db"), clock, ids).unwrap()
    }

    const DEFAULT: EpubReading = EpubReading {
        flow: Flow::Paginated,
        style: ReadingStyle::Custom,
        font_size: 100,
        font_family: FontFamily::Serif,
        line_height: LineHeight::Normal,
        text_width: TextWidth::Medium,
    };

    const CUSTOM: EpubReading = EpubReading {
        flow: Flow::Scrolled,
        style: ReadingStyle::Custom,
        font_size: 130,
        font_family: FontFamily::Serif,
        line_height: LineHeight::Relaxed,
        text_width: TextWidth::Narrow,
    };

    #[test]
    fn epub_reading_preferences_round_trip_and_unreadable_is_default() {
        let dir = tempfile::tempdir().unwrap();

        let never_set = open(&dir).epub_reading().unwrap();
        open(&dir).set_epub_reading(CUSTOM).unwrap();
        let reopened = open(&dir).epub_reading().unwrap();
        let unreadable = json!({ "flow": "sideways", "font_size": 130 });
        open(&dir)
            .set_preference("epub.reading", &unreadable)
            .unwrap();
        let after_garbage = open(&dir).epub_reading().unwrap();

        assert_eq!(
            (never_set, reopened, after_garbage),
            (DEFAULT, CUSTOM, DEFAULT)
        );
    }
}
