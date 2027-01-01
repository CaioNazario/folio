//! The app's preferences kept in the global database (spec 02):
//! interface language, theme, the fonts, the reading of EPUB and the view
//! of the library.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;

use crate::db::GlobalDb;
use crate::epub::EpubReading;
use crate::{Error, Result};

/// The interface language; `System` follows the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Language {
    System,
    #[serde(rename = "pt-BR")]
    PtBr,
    En,
}

/// The color theme; `System` follows the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Theme {
    System,
    Dark,
    Light,
}

/// How the library of the Home shows its documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum LibraryView {
    Grid,
    List,
}

impl Default for Preferences {
    /// Follow the system language; dark theme, as in the design.
    fn default() -> Self {
        Self {
            language: Language::System,
            theme: Theme::Dark,
            epub_reading: EpubReading::default(),
            interface_font: None,
            reading_font: None,
            library_view: LibraryView::Grid,
        }
    }
}

/// Every preference the UI reads at startup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Preferences {
    pub language: Language,
    pub theme: Theme,
    /// How EPUB books are read (spec 14).
    pub epub_reading: EpubReading,
    /// The installed family of the interface; `None` is Folio's default.
    pub interface_font: Option<String>,
    /// The installed family of the reading; `None` is Folio's default.
    pub reading_font: Option<String>,
    pub library_view: LibraryView,
}

impl GlobalDb {
    /// The stored preferences, with the default for each one not stored.
    pub fn preferences(&self) -> Result<Preferences> {
        let defaults = Preferences::default();
        Ok(Preferences {
            language: self.stored(LANGUAGE)?.unwrap_or(defaults.language),
            theme: self.stored(THEME)?.unwrap_or(defaults.theme),
            epub_reading: self.epub_reading()?,
            interface_font: self.stored_font(INTERFACE_FONT)?,
            reading_font: self.stored_font(READING_FONT)?,
            library_view: self.stored(LIBRARY_VIEW)?.unwrap_or(defaults.library_view),
        })
    }

    /// Stores the interface language.
    pub fn set_language(&self, language: Language) -> Result<()> {
        self.set_preference(LANGUAGE, &json!(language))
    }

    /// Stores the color theme.
    pub fn set_theme(&self, theme: Theme) -> Result<()> {
        self.set_preference(THEME, &json!(theme))
    }

    /// Stores how the library shows its documents.
    pub fn set_library_view(&self, view: LibraryView) -> Result<()> {
        self.set_preference(LIBRARY_VIEW, &json!(view))
    }

    /// Stores the interface font; `None` goes back to Folio's default.
    pub fn set_interface_font(&self, name: Option<&str>) -> Result<()> {
        self.set_font(INTERFACE_FONT, name)
    }

    /// Stores the reading font; `None` goes back to Folio's default.
    pub fn set_reading_font(&self, name: Option<&str>) -> Result<()> {
        self.set_font(READING_FONT, name)
    }

    fn set_font(&self, key: &str, name: Option<&str>) -> Result<()> {
        let name = name.map(valid_font_name).transpose()?;
        self.set_preference(key, &json!(name))
    }

    /// The font under `key`; one that is not valid reads as the default.
    fn stored_font(&self, key: &str) -> Result<Option<String>> {
        let stored: Option<String> = self.stored(key)?;
        let valid = stored
            .as_deref()
            .and_then(|name| valid_font_name(name).ok());
        Ok(valid.map(str::to_owned))
    }

    /// The preference `key`, when it is stored and readable.
    fn stored<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let value = self.preference(key)?;
        Ok(value.and_then(|value| serde_json::from_value(value).ok()))
    }
}

const MAX_FONT_NAME_CHARS: usize = 100;

/// Whether `character` could end the name or the rule it is written in.
fn breaks_css(character: char) -> bool {
    character.is_control() || FORBIDDEN_IN_CSS.contains(&character)
}

const FORBIDDEN_IN_CSS: [char; 7] = ['\'', '"', '`', '\\', '{', '}', ';'];

/// The name as it is stored, when it can go into the CSS (spec 02).
pub(crate) fn valid_font_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let length = name.chars().count();
    if !(1..=MAX_FONT_NAME_CHARS).contains(&length) || name.chars().any(breaks_css) {
        return Err(Error::InvalidFontName);
    }
    Ok(name)
}

const LANGUAGE: &str = "language";
const THEME: &str = "theme";
const INTERFACE_FONT: &str = "interfaceFont";
const READING_FONT: &str = "readingFont";
const LIBRARY_VIEW: &str = "library.view";

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::to_value;

    use super::*;
    use crate::testing::{ManualClock, SequentialIds};

    fn open(dir: &tempfile::TempDir) -> GlobalDb {
        let clock = Arc::new(ManualClock::at(1_000));
        let ids = Arc::new(SequentialIds::default());
        GlobalDb::open(&dir.path().join("folio.db"), clock, ids).unwrap()
    }

    #[test]
    fn preferences_default_to_system_language_and_dark_theme() {
        let dir = tempfile::tempdir().unwrap();

        let preferences = open(&dir).preferences().unwrap();

        assert_eq!(
            preferences,
            Preferences {
                language: Language::System,
                theme: Theme::Dark,
                epub_reading: EpubReading::default(),
                interface_font: None,
                reading_font: None,
                library_view: LibraryView::Grid,
            }
        );
    }

    #[test]
    fn language_and_theme_serialize_as_spec_strings() {
        let languages =
            [Language::System, Language::PtBr, Language::En].map(|l| to_value(l).unwrap());
        let themes = [Theme::System, Theme::Dark, Theme::Light].map(|t| to_value(t).unwrap());

        assert_eq!(languages, [json!("system"), json!("pt-BR"), json!("en")]);
        assert_eq!(themes, [json!("system"), json!("dark"), json!("light")]);
    }

    #[test]
    fn set_language_persists_across_reopening() {
        let dir = tempfile::tempdir().unwrap();
        open(&dir).set_language(Language::En).unwrap();

        let preferences = open(&dir).preferences().unwrap();

        assert_eq!(preferences.language, Language::En);
    }

    #[test]
    fn set_theme_persists_across_reopening() {
        let dir = tempfile::tempdir().unwrap();
        open(&dir).set_theme(Theme::Light).unwrap();

        let preferences = open(&dir).preferences().unwrap();

        assert_eq!(preferences.theme, Theme::Light);
    }

    #[test]
    fn unreadable_stored_preference_falls_back_to_default() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);
        db.set_preference("language", &serde_json::json!("klingon"))
            .unwrap();
        db.set_preference("theme", &serde_json::json!(42)).unwrap();

        assert_eq!(db.preferences().unwrap(), Preferences::default());
    }

    #[test]
    fn preferences_include_the_epub_reading() {
        let dir = tempfile::tempdir().unwrap();
        let reading = EpubReading {
            font_size: 150,
            ..EpubReading::default()
        };
        open(&dir).set_epub_reading(reading).unwrap();

        let preferences = open(&dir).preferences().unwrap();

        assert_eq!(preferences.epub_reading, reading);
    }

    #[test]
    fn fonts_are_absent_by_default() {
        let dir = tempfile::tempdir().unwrap();

        let preferences = open(&dir).preferences().unwrap();

        assert_eq!(
            (preferences.interface_font, preferences.reading_font),
            (None, None)
        );
    }

    fn fonts(db: &GlobalDb) -> (Option<String>, Option<String>) {
        let preferences = db.preferences().unwrap();
        (preferences.interface_font, preferences.reading_font)
    }

    #[test]
    fn sets_interface_font_without_changing_reading_font() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);

        db.set_interface_font(Some("Inter")).unwrap();

        assert_eq!(fonts(&db), (Some("Inter".to_owned()), None));
    }

    #[test]
    fn sets_reading_font_without_changing_interface_font() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);
        db.set_interface_font(Some("Inter")).unwrap();

        db.set_reading_font(Some("Literata")).unwrap();

        let expected = (Some("Inter".to_owned()), Some("Literata".to_owned()));
        assert_eq!(fonts(&db), expected);
    }

    #[test]
    fn null_font_goes_back_to_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);
        db.set_interface_font(Some("Inter")).unwrap();
        db.set_reading_font(Some("Literata")).unwrap();

        db.set_interface_font(None).unwrap();
        db.set_reading_font(None).unwrap();

        assert_eq!(fonts(&db), (None, None));
    }

    #[test]
    fn font_name_is_trimmed() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);

        db.set_interface_font(Some("  IBM Plex Sans \n")).unwrap();

        assert_eq!(fonts(&db).0.as_deref(), Some("IBM Plex Sans"));
    }

    #[test]
    fn blank_font_name_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);

        let results = ["", "   "].map(|name| db.set_interface_font(Some(name)));

        assert!(
            matches!(
                results,
                [Err(Error::InvalidFontName), Err(Error::InvalidFontName)]
            ),
            "{results:?}"
        );
    }

    #[test]
    fn font_name_with_100_characters_is_accepted_and_with_101_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);

        // Two bytes each: the limit counts characters, not bytes.
        let results = [100, 101].map(|length| db.set_interface_font(Some(&"é".repeat(length))));

        assert!(
            matches!(results, [Ok(()), Err(Error::InvalidFontName)]),
            "{results:?}"
        );
    }

    #[test]
    fn font_name_with_a_forbidden_character_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);
        let forbidden = ['\n', '\u{7}', '\u{9f}', '\'', '"', '`', '\\', '{', '}', ';'];

        let accepted: Vec<char> = forbidden
            .into_iter()
            .filter(|c| {
                let result = db.set_interface_font(Some(&format!("In{c}ter")));
                !matches!(result, Err(Error::InvalidFontName))
            })
            .collect();

        assert_eq!(accepted, Vec::<char>::new());
    }

    #[test]
    fn rejected_font_name_keeps_the_stored_one() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);
        db.set_interface_font(Some("Inter")).unwrap();
        db.set_reading_font(Some("Literata")).unwrap();

        db.set_interface_font(Some("a;b")).unwrap_err();
        db.set_reading_font(Some("")).unwrap_err();

        let expected = (Some("Inter".to_owned()), Some("Literata".to_owned()));
        assert_eq!(fonts(&db), expected);
    }

    #[test]
    fn stored_font_name_that_is_not_valid_reads_as_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let db = open(&dir);
        db.set_preference("interfaceFont", &json!("a\"; }"))
            .unwrap();
        db.set_preference("readingFont", &json!("é".repeat(101)))
            .unwrap();

        assert_eq!(fonts(&db), (None, None));
    }

    #[test]
    fn library_view_is_grid_until_chosen() {
        let dir = tempfile::tempdir().unwrap();

        let preferences = open(&dir).preferences().unwrap();

        assert_eq!(preferences.library_view, LibraryView::Grid);
    }

    #[test]
    fn library_view_survives_reopening_the_database() {
        let dir = tempfile::tempdir().unwrap();
        open(&dir).set_library_view(LibraryView::List).unwrap();

        let preferences = open(&dir).preferences().unwrap();

        assert_eq!(preferences.library_view, LibraryView::List);
    }
}
