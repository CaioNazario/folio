//! Where the user stopped reading, to continue from there (spec 06,
//! "Continuar de onde parou").

use std::collections::HashMap;

use rusqlite::{OptionalExtension, Row};
use uuid::Uuid;

use crate::db::columns::uuid_column;
use crate::documents::Format;
use crate::workspace::Workspace;
use crate::{Error, Result};

/// A place in a document, in the unit its format pages by.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(tag = "kind")]
#[ts(export)]
pub enum ReadingPosition {
    /// Page number, from 1 (PDF, DOCX, ODT).
    Page { page: u32 },
    /// Fraction of the scroll, from 0 to 1 (MD, TXT, RTF). An ODT saved before
    /// the paged reading also returns it, until a page replaces it.
    Scroll { fraction: f64 },
    /// First visible data row, from 1 (CSV, TSV).
    Row { row: u32 },
    /// The open sheet, by its number in the workbook, and its first visible
    /// data row, both from 1 (XLSX, ODS).
    Sheet { sheet: u32, row: u32 },
    /// The chapter, from 1, and the fraction of it read, from 0 to 1 (EPUB).
    Chapter { chapter: u32, fraction: f64 },
}

/// A position as the database keeps it.
struct Stored {
    value: f64,
    part: Option<u32>,
    /// The value is a scroll fraction saved before the paged reading of ODT.
    legacy_scroll: bool,
}

impl ReadingPosition {
    /// Paged formats (PDF, DOCX, ODT) take a page from 1; the others, a
    /// scroll fraction from 0 to 1. A new ODT scroll is refused: only the
    /// old ones remain, read back by `from_stored`.
    fn fits(self, format: Format) -> bool {
        match (self, format) {
            (Self::Page { page }, Format::Pdf | Format::Docx | Format::Odt) => page >= 1,
            (Self::Scroll { fraction }, Format::Md | Format::Txt | Format::Rtf) => {
                (0.0..=1.0).contains(&fraction)
            }
            (Self::Row { row }, Format::Csv) => row >= 1,
            (Self::Sheet { sheet, row }, Format::Xlsx | Format::Ods) => sheet >= 1 && row >= 1,
            (Self::Chapter { chapter, fraction }, Format::Epub) => {
                chapter >= 1 && (0.0..=1.0).contains(&fraction)
            }
            _ => false,
        }
    }

    /// The stored value (the page, the fraction or the row) and, for the
    /// positions with two numbers, the part it is in (the sheet, the
    /// chapter).
    fn stored(self) -> (f64, Option<u32>) {
        match self {
            Self::Page { page } => (f64::from(page), None),
            Self::Scroll { fraction } => (fraction, None),
            Self::Row { row } => (f64::from(row), None),
            Self::Sheet { sheet, row } => (f64::from(row), Some(sheet)),
            Self::Chapter { chapter, fraction } => (fraction, Some(chapter)),
        }
    }

    /// The `stored` position read back in the unit of `format`.
    fn from_stored(format: Format, stored: Stored) -> Option<Self> {
        let Stored {
            value,
            part,
            legacy_scroll,
        } = stored;
        match format {
            Format::Odt if legacy_scroll => Some(Self::Scroll { fraction: value }),
            Format::Pdf | Format::Docx | Format::Odt => Some(Self::Page { page: value as u32 }),
            Format::Md | Format::Txt | Format::Rtf => Some(Self::Scroll { fraction: value }),
            Format::Csv => Some(Self::Row { row: value as u32 }),
            Format::Xlsx | Format::Ods => part.map(|sheet| Self::Sheet {
                sheet,
                row: value as u32,
            }),
            Format::Epub => part.map(|chapter| Self::Chapter {
                chapter,
                fraction: value,
            }),
            // These formats never save a position.
            Format::Jpeg | Format::Png => None,
        }
    }
}

impl Workspace {
    /// Keeps `position` as where the user stopped in the document `id`.
    pub fn save_position(&self, id: Uuid, position: ReadingPosition) -> Result<()> {
        if !position.fits(self.document(id)?.format) {
            return Err(Error::InvalidPosition);
        }
        let (value, part) = position.stored();
        self.conn()
            .execute(SAVE, (id.to_string(), value, part))
            .map(drop)
            .map_err(|e| self.db_error(e))
    }

    /// Where the user stopped in the document `id`, if anywhere.
    pub fn position(&self, id: Uuid) -> Result<Option<ReadingPosition>> {
        let row = self
            .conn()
            .query_row(LOAD, [id.to_string()], |row| {
                let stored = Stored {
                    value: row.get(1)?,
                    part: row.get(2)?,
                    legacy_scroll: row.get(3)?,
                };
                Ok((row.get(0)?, stored))
            })
            .optional()
            .map_err(|e| self.db_error(e))?;
        Ok(row.and_then(|(format, stored)| ReadingPosition::from_stored(format, stored)))
    }
}

/// When each recent document was opened and where the user stopped.
pub(crate) type ReadingStates = HashMap<Uuid, (i64, Option<ReadingPosition>)>;

impl Workspace {
    /// The reading state of every recent document, in one query.
    pub(crate) fn reading_states(&self) -> Result<ReadingStates> {
        let conn = self.conn();
        let query = || -> rusqlite::Result<ReadingStates> {
            conn.prepare(LOAD_ALL)?
                .query_map([], reading_state_row)?
                .collect()
        };
        query().map_err(|e| self.db_error(e))
    }
}

fn reading_state_row(row: &Row<'_>) -> rusqlite::Result<(Uuid, (i64, Option<ReadingPosition>))> {
    let format = row.get(1)?;
    let value: Option<f64> = row.get(3)?;
    let part = row.get(4)?;
    let legacy_scroll = row.get(5)?;
    let position = value.and_then(|value| {
        let stored = Stored {
            value,
            part,
            legacy_scroll,
        };
        ReadingPosition::from_stored(format, stored)
    });
    Ok((uuid_column(row, 0)?, (row.get(2)?, position)))
}

const LOAD_ALL: &str = "SELECT r.document_id, d.format, r.opened_at, r.position,
     r.position_part, r.position_is_scroll
     FROM recent_documents r JOIN documents d ON d.id = r.document_id";

const SAVE: &str =
    "UPDATE recent_documents SET position = ?2, position_part = ?3, position_is_scroll = 0
     WHERE document_id = ?1";

const LOAD: &str = "SELECT d.format, r.position, r.position_part, r.position_is_scroll
     FROM recent_documents r JOIN documents d ON d.id = r.document_id
     WHERE r.document_id = ?1 AND r.position IS NOT NULL";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::test_docs::write_doc;
    use crate::workspace::test_env::TestEnv;

    /// Indexed and opened, as the Reader leaves it before saving a position.
    fn opened(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
        let path = write_doc(workspace, path, content);
        let id = workspace.index_file(&path).unwrap().unwrap().id;
        workspace.record_opened(id).unwrap();
        id
    }

    #[test]
    fn saved_position_is_returned_for_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let pdf = opened(&workspace, "Livro.pdf", b"%PDF-1.7\n");
        let txt = opened(&workspace, "Nota.txt", b"text");

        workspace
            .save_position(pdf, ReadingPosition::Page { page: 12 })
            .unwrap();
        workspace
            .save_position(txt, ReadingPosition::Scroll { fraction: 0.5 })
            .unwrap();

        assert_eq!(
            (
                workspace.position(pdf).unwrap(),
                workspace.position(txt).unwrap()
            ),
            (
                Some(ReadingPosition::Page { page: 12 }),
                Some(ReadingPosition::Scroll { fraction: 0.5 })
            )
        );
    }

    #[test]
    fn rtf_position_is_saved_and_restored_as_scroll() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let rtf = opened(&workspace, "Carta.rtf", b"{\\rtf1 texto}");

        workspace
            .save_position(rtf, ReadingPosition::Scroll { fraction: 0.25 })
            .unwrap();

        assert_eq!(
            workspace.position(rtf).unwrap(),
            Some(ReadingPosition::Scroll { fraction: 0.25 })
        );
    }

    #[test]
    fn odt_page_position_is_saved_and_restored_as_page() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = crate::readers::test_odt::odt("<text:p>oi</text:p>");
        let odt = opened(&workspace, "Carta.odt", &content);

        workspace
            .save_position(odt, ReadingPosition::Page { page: 3 })
            .unwrap();

        assert_eq!(
            workspace.position(odt).unwrap(),
            Some(ReadingPosition::Page { page: 3 })
        );
    }

    #[test]
    fn scroll_position_on_odt_fails() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = crate::readers::test_odt::odt("<text:p>oi</text:p>");
        let odt = opened(&workspace, "Carta.odt", &content);

        let result = workspace.save_position(odt, ReadingPosition::Scroll { fraction: 0.25 });

        assert!(matches!(result, Err(Error::InvalidPosition)));
    }

    #[test]
    fn page_zero_on_odt_fails() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = crate::readers::test_odt::odt("<text:p>oi</text:p>");
        let odt = opened(&workspace, "Carta.odt", &content);

        let result = workspace.save_position(odt, ReadingPosition::Page { page: 0 });

        assert!(matches!(result, Err(Error::InvalidPosition)));
    }

    /// An ODT whose position was saved as a scroll fraction, before the paged
    /// reading (spec 16).
    fn odt_with_legacy_scroll(workspace: &Workspace) -> Uuid {
        let content = crate::readers::test_odt::odt("<text:p>oi</text:p>");
        let odt = opened(workspace, "Carta.odt", &content);
        let legacy = "UPDATE recent_documents SET position = 0.5, position_is_scroll = 1
                      WHERE document_id = ?1";
        workspace.conn().execute(legacy, [odt.to_string()]).unwrap();
        odt
    }

    #[test]
    fn legacy_odt_scroll_position_is_returned_as_scroll() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = odt_with_legacy_scroll(&workspace);

        assert_eq!(
            workspace.position(odt).unwrap(),
            Some(ReadingPosition::Scroll { fraction: 0.5 })
        );
    }

    #[test]
    fn saving_odt_page_replaces_legacy_scroll() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let odt = odt_with_legacy_scroll(&workspace);

        workspace
            .save_position(odt, ReadingPosition::Page { page: 2 })
            .unwrap();

        assert_eq!(
            workspace.position(odt).unwrap(),
            Some(ReadingPosition::Page { page: 2 })
        );
    }

    #[test]
    fn page_position_on_text_document_fails() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let txt = opened(&workspace, "Nota.txt", b"text");

        let result = workspace.save_position(txt, ReadingPosition::Page { page: 3 });

        assert!(matches!(result, Err(Error::InvalidPosition)));
        assert_eq!(workspace.position(txt).unwrap(), None);
    }

    #[test]
    fn scroll_position_on_paged_document_fails() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let pdf = opened(&workspace, "Livro.pdf", b"%PDF-1.7\n");

        let result = workspace.save_position(pdf, ReadingPosition::Scroll { fraction: 0.5 });

        assert!(matches!(result, Err(Error::InvalidPosition)));
    }

    #[test]
    fn scroll_fraction_outside_0_to_1_is_rejected() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let txt = opened(&workspace, "Nota.txt", b"text");

        let rejected = [-0.1, 1.5, f64::NAN]
            .map(|fraction| workspace.save_position(txt, ReadingPosition::Scroll { fraction }))
            .map(|result| matches!(result, Err(Error::InvalidPosition)));

        assert_eq!(rejected, [true, true, true]);
    }

    #[test]
    fn page_zero_is_rejected() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let pdf = opened(&workspace, "Livro.pdf", b"%PDF-1.7\n");

        let result = workspace.save_position(pdf, ReadingPosition::Page { page: 0 });

        assert!(matches!(result, Err(Error::InvalidPosition)));
    }

    #[test]
    fn reading_position_serializes_with_kind_tag() {
        let page = serde_json::to_value(ReadingPosition::Page { page: 3 }).unwrap();
        let scroll = serde_json::to_value(ReadingPosition::Scroll { fraction: 0.5 }).unwrap();

        assert_eq!(page, serde_json::json!({ "kind": "Page", "page": 3 }));
        assert_eq!(
            scroll,
            serde_json::json!({ "kind": "Scroll", "fraction": 0.5 })
        );
    }

    #[test]
    fn new_formats_accept_no_reading_position() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let csv = opened(&workspace, "Dados.csv", b"a,b\n");
        let png = opened(&workspace, "Logo.png", b"\x89PNG\r\n\x1a\n");

        for id in [csv, png] {
            let scroll = workspace.save_position(id, ReadingPosition::Scroll { fraction: 0.5 });
            let page = workspace.save_position(id, ReadingPosition::Page { page: 1 });
            assert!(matches!(scroll, Err(Error::InvalidPosition)));
            assert!(matches!(page, Err(Error::InvalidPosition)));
            assert_eq!(workspace.position(id).unwrap(), None);
        }
    }

    #[test]
    fn saves_and_restores_row_position_for_csv() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let csv = opened(&workspace, "Dados.csv", b"a,b\n1,2\n");

        workspace
            .save_position(csv, ReadingPosition::Row { row: 42 })
            .unwrap();

        assert_eq!(
            workspace.position(csv).unwrap(),
            Some(ReadingPosition::Row { row: 42 })
        );
    }

    #[test]
    fn rejects_row_position_for_non_csv_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let pdf = opened(&workspace, "Livro.pdf", b"%PDF-1.7\n");

        let result = workspace.save_position(pdf, ReadingPosition::Row { row: 1 });

        assert!(matches!(result, Err(Error::InvalidPosition)));
    }

    #[test]
    fn rejects_row_position_below_one_for_csv() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let csv = opened(&workspace, "Dados.csv", b"a,b\n");

        let result = workspace.save_position(csv, ReadingPosition::Row { row: 0 });

        assert!(matches!(result, Err(Error::InvalidPosition)));
    }

    #[test]
    fn rejects_page_and_scroll_position_for_csv() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let csv = opened(&workspace, "Dados.csv", b"a,b\n");

        let page = workspace.save_position(csv, ReadingPosition::Page { page: 1 });
        let scroll = workspace.save_position(csv, ReadingPosition::Scroll { fraction: 0.5 });

        assert!(matches!(page, Err(Error::InvalidPosition)));
        assert!(matches!(scroll, Err(Error::InvalidPosition)));
    }
}
