//! Where the user stopped reading, to continue from there (spec 06,
//! "Continuar de onde parou").

use rusqlite::OptionalExtension;
use uuid::Uuid;

use crate::documents::Format;
use crate::workspace::Workspace;
use crate::{Error, Result};

/// A place in a document, in the unit its format pages by.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(tag = "kind")]
#[ts(export)]
pub enum ReadingPosition {
    /// Page number, from 1 (PDF, DOCX).
    Page { page: u32 },
    /// Fraction of the scroll, from 0 to 1 (MD, TXT).
    Scroll { fraction: f64 },
    /// First visible data row, from 1 (CSV, TSV).
    Row { row: u32 },
    /// The open sheet, by its number in the workbook, and its first visible
    /// data row, both from 1 (XLSX, ODS).
    Sheet { sheet: u32, row: u32 },
    /// The chapter, from 1, and the fraction of it read, from 0 to 1 (EPUB).
    Chapter { chapter: u32, fraction: f64 },
}

impl ReadingPosition {
    /// Paged formats take a page from 1; the others, a scroll fraction from
    /// 0 to 1.
    fn fits(self, format: Format) -> bool {
        match (self, format) {
            (Self::Page { page }, Format::Pdf | Format::Docx) => page >= 1,
            (Self::Scroll { fraction }, Format::Md | Format::Txt | Format::Rtf | Format::Odt) => {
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

    /// The stored `value` and `part` read back in the unit of `format`.
    fn from_stored(format: Format, value: f64, part: Option<u32>) -> Option<Self> {
        match format {
            Format::Pdf | Format::Docx => Some(Self::Page { page: value as u32 }),
            Format::Md | Format::Txt | Format::Rtf | Format::Odt => {
                Some(Self::Scroll { fraction: value })
            }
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
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .optional()
            .map_err(|e| self.db_error(e))?;
        Ok(row.and_then(|(format, value, part)| ReadingPosition::from_stored(format, value, part)))
    }
}

const SAVE: &str =
    "UPDATE recent_documents SET position = ?2, position_part = ?3 WHERE document_id = ?1";

const LOAD: &str = "SELECT d.format, r.position, r.position_part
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
    fn odt_position_is_saved_and_restored_as_scroll() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let content = crate::readers::test_odt::odt("<text:p>oi</text:p>");
        let odt = opened(&workspace, "Carta.odt", &content);

        workspace
            .save_position(odt, ReadingPosition::Scroll { fraction: 0.25 })
            .unwrap();

        assert_eq!(
            workspace.position(odt).unwrap(),
            Some(ReadingPosition::Scroll { fraction: 0.25 })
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
