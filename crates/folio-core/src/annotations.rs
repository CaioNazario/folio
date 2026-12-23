//! Annotations on EPUB books: marked passages and their notes, kept in the
//! `annotations` table of the workspace.

use rusqlite::{OptionalExtension, Row};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use crate::db::columns::uuid_column;
use crate::documents::Format;
use crate::workspace::Workspace;
use crate::{Error, Result};

/// The longest quote and the longest note, in characters.
const MAX_TEXT_CHARS: u32 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AnnotationStyle {
    Highlight,
    Underline,
    Squiggly,
    Strikethrough,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AnnotationColor {
    Yellow,
    Red,
    Green,
    Blue,
    Purple,
}

/// An annotation before it is kept. `chapter` counts from 1; `start` and
/// `end` are character positions in the text of the chapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NewAnnotation {
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
    pub quote: String,
    pub style: AnnotationStyle,
    pub color: AnnotationColor,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Annotation {
    pub id: Uuid,
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
    pub quote: String,
    pub style: AnnotationStyle,
    pub color: AnnotationColor,
    pub note: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Workspace {
    /// The annotations of `id`, by chapter and then by start.
    pub fn annotations(&self, id: Uuid) -> Result<Vec<Annotation>> {
        let conn = self.conn();
        let query = || -> rusqlite::Result<Vec<Annotation>> {
            conn.prepare(LIST)?
                .query_map([id.to_string()], annotation_row)?
                .collect()
        };
        query().map_err(|e| self.db_error(e))
    }

    /// Keeps a new annotation on the book `id`.
    pub fn add_annotation(&self, id: Uuid, new: NewAnnotation) -> Result<Annotation> {
        check_new(&new)?;
        if self.document(id)?.format != Format::Epub {
            return Err(Error::AnnotationsUnsupported(id));
        }
        let annotation = self.stamped(new);
        self.insert_annotation(id, &annotation)
            .map_err(|e| self.db_error(e))?;
        Ok(annotation)
    }

    /// Changes how the annotation looks and its note.
    pub fn update_annotation(
        &self,
        annotation_id: Uuid,
        style: AnnotationStyle,
        color: AnnotationColor,
        note: &str,
    ) -> Result<Annotation> {
        check_note(note)?;
        let params = (
            annotation_id.to_string(),
            enum_name(&style).map_err(|e| self.db_error(e))?,
            enum_name(&color).map_err(|e| self.db_error(e))?,
            note,
            self.clock.now_millis(),
        );
        self.conn()
            .query_row(UPDATE, params, annotation_row)
            .optional()
            .map_err(|e| self.db_error(e))?
            .ok_or(Error::AnnotationNotFound(annotation_id))
    }

    pub fn delete_annotation(&self, annotation_id: Uuid) -> Result<()> {
        let deleted = self
            .conn()
            .execute(DELETE, [annotation_id.to_string()])
            .map_err(|e| self.db_error(e))?;
        if deleted == 0 {
            return Err(Error::AnnotationNotFound(annotation_id));
        }
        Ok(())
    }

    /// `new` with its id and dates.
    fn stamped(&self, new: NewAnnotation) -> Annotation {
        let now = self.clock.now_millis();
        Annotation {
            id: self.ids.new_id(),
            chapter: new.chapter,
            start: new.start,
            end: new.end,
            quote: new.quote,
            style: new.style,
            color: new.color,
            note: new.note,
            created_at: now,
            updated_at: now,
        }
    }

    fn insert_annotation(&self, document: Uuid, a: &Annotation) -> rusqlite::Result<()> {
        let params = rusqlite::params![
            a.id.to_string(),
            document.to_string(),
            a.chapter,
            a.start,
            a.end,
            a.quote,
            enum_name(&a.style)?,
            enum_name(&a.color)?,
            a.note,
            a.created_at,
            a.updated_at,
        ];
        self.conn().execute(INSERT, params).map(drop)
    }
}

fn check_new(new: &NewAnnotation) -> Result<()> {
    if new.chapter == 0 || new.start >= new.end {
        return Err(Error::InvalidAnnotationRange);
    }
    if new.quote.trim().is_empty() || too_long(&new.quote) {
        return Err(Error::InvalidQuote {
            max: MAX_TEXT_CHARS,
        });
    }
    check_note(&new.note)
}

fn check_note(note: &str) -> Result<()> {
    if too_long(note) {
        return Err(Error::NoteTooLong {
            max: MAX_TEXT_CHARS,
        });
    }
    Ok(())
}

fn too_long(text: &str) -> bool {
    text.chars().count() > MAX_TEXT_CHARS as usize
}

/// The name a style or color is stored under: the one it has on the bridge.
fn enum_name(value: &impl Serialize) -> rusqlite::Result<String> {
    match serde_json::to_value(value) {
        Ok(Value::String(name)) => Ok(name),
        other => Err(rusqlite::Error::ToSqlConversionFailure(
            format!("not a unit variant: {other:?}").into(),
        )),
    }
}

fn enum_column<T: DeserializeOwned>(row: &Row<'_>, index: usize) -> rusqlite::Result<T> {
    let name = Value::String(row.get(index)?);
    serde_json::from_value(name).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(index, rusqlite::types::Type::Text, e.into())
    })
}

fn annotation_row(row: &Row<'_>) -> rusqlite::Result<Annotation> {
    Ok(Annotation {
        id: uuid_column(row, 0)?,
        chapter: row.get(1)?,
        start: row.get(2)?,
        end: row.get(3)?,
        quote: row.get(4)?,
        style: enum_column(row, 5)?,
        color: enum_column(row, 6)?,
        note: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

const LIST: &str = "SELECT id, chapter, \"start\", \"end\", quote, style, color, note,
         created_at, updated_at
     FROM annotations WHERE document_id = ?1 ORDER BY chapter, \"start\", id";

const INSERT: &str = "INSERT INTO annotations (id, document_id, chapter, \"start\", \"end\",
         quote, style, color, note, created_at, updated_at)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)";

const UPDATE: &str = "UPDATE annotations
     SET style = ?2, color = ?3, note = ?4, updated_at = ?5 WHERE id = ?1
     RETURNING id, chapter, \"start\", \"end\", quote, style, color, note,
         created_at, updated_at";

const DELETE: &str = "DELETE FROM annotations WHERE id = ?1";
