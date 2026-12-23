//! The `\info` group of an RTF (spec 15, "Metadados").

use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use serde_json::{Map, Value};

use crate::model::Metadata;

/// A text field of `\info`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoText {
    Title,
    Author,
    Subject,
    Keywords,
    Comments,
    Company,
}

impl InfoText {
    /// The field of the control word `name`.
    pub fn of(name: &str) -> Option<Self> {
        Some(match name {
            "title" => Self::Title,
            "author" => Self::Author,
            "subject" => Self::Subject,
            "keywords" => Self::Keywords,
            "doccomm" => Self::Comments,
            "company" => Self::Company,
            _ => return None,
        })
    }
}

/// `\creatim` or `\revtim`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoDate {
    Created,
    Modified,
}

/// The parts of a date: `\yr`, `\mo`, `\dy`, `\hr`, `\min`, `\sec`.
#[derive(Debug, Default)]
struct DateParts([Option<i32>; 6]);

const DATE_WORDS: [&str; 6] = ["yr", "mo", "dy", "hr", "min", "sec"];

impl DateParts {
    /// Milliseconds since the epoch, the clock of the writer taken as UTC.
    fn millis(&self) -> Option<i64> {
        let [year, month, day, hour, minute, second] = self.0.map(|part| part.unwrap_or(0));
        let date = DateTime::new(
            i16::try_from(year).ok()?,
            i8::try_from(month).ok()?,
            i8::try_from(day).ok()?,
            i8::try_from(hour).ok()?,
            i8::try_from(minute).ok()?,
            i8::try_from(second).ok()?,
            0,
        );
        Some(
            TimeZone::UTC
                .to_timestamp(date.ok()?)
                .ok()?
                .as_millisecond(),
        )
    }
}

/// What the `\info` group says.
#[derive(Debug, Default)]
pub struct Info {
    texts: [String; 6],
    dates: [DateParts; 2],
    pages: Option<u32>,
}

impl Info {
    pub fn text(&mut self, field: InfoText, text: &str) {
        self.texts[field as usize].push_str(text);
    }

    /// A part of the date `date`, from the word `name`.
    pub fn date_part(&mut self, date: InfoDate, name: &str, value: Option<i32>) {
        if let Some(index) = DATE_WORDS.iter().position(|word| *word == name) {
            self.dates[date as usize].0[index] = value;
        }
    }

    /// `\nofpagesN`.
    pub fn pages(&mut self, pages: Option<i32>) {
        self.pages = pages.and_then(|pages| u32::try_from(pages).ok());
    }

    /// The metadata; an empty field is left out.
    pub fn metadata(self) -> Metadata {
        let [title, author, subject, keywords, comments, company] = self.texts.map(non_empty);
        let mut extra = Map::new();
        for (key, value) in [("comments", comments), ("company", company)] {
            if let Some(value) = value {
                extra.insert(key.into(), Value::String(value));
            }
        }
        Metadata {
            pages_estimated: None,
            title,
            author,
            subject,
            keywords: keywords.map(|k| split_keywords(&k)).unwrap_or_default(),
            created_at: self.dates[InfoDate::Created as usize].millis(),
            modified_at: self.dates[InfoDate::Modified as usize].millis(),
            pages: self.pages,
            extra,
        }
    }
}

fn non_empty(text: String) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Keywords separated by commas or semicolons.
fn split_keywords(keywords: &str) -> Vec<String> {
    let words = keywords
        .split([',', ';'])
        .map(str::trim)
        .filter(|w| !w.is_empty());
    words.map(str::to_string).collect()
}
