//! How far the user read a document (spec 17, "Progresso").

use crate::epub::CHAPTERS_KEY;
use crate::metadata::has_estimated_pages;
use crate::model::Metadata;
use crate::recents::ReadingPosition;

/// The part of the document before `position`, from 0 to 1. `None` when
/// there is no position or nothing reliable to measure it against.
pub fn progress(position: Option<ReadingPosition>, metadata: Option<&Metadata>) -> Option<f64> {
    let measured = match position? {
        ReadingPosition::Scroll { fraction } => Some(fraction),
        ReadingPosition::Page { page } => Some(f64::from(page) / page_total(metadata?)?),
        ReadingPosition::Chapter { chapter, fraction } => {
            let before = f64::from(chapter) - 1.0;
            Some((before + fraction) / chapter_total(metadata?)?)
        }
        ReadingPosition::Row { .. } | ReadingPosition::Sheet { .. } => None,
    };
    measured.map(|part| part.min(1.0))
}

/// The pages of the document, unless Folio only estimated them.
fn page_total(metadata: &Metadata) -> Option<f64> {
    if has_estimated_pages(metadata) {
        return None;
    }
    metadata.pages.filter(|&pages| pages > 0).map(f64::from)
}

/// The chapters of an EPUB.
fn chapter_total(metadata: &Metadata) -> Option<f64> {
    let chapters = metadata.extra.get(CHAPTERS_KEY)?.as_u64()?;
    let chapters = u32::try_from(chapters).ok()?;
    (chapters > 0).then(|| f64::from(chapters))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::paged_metadata;

    #[test]
    fn no_position_has_no_progress() {
        assert_eq!(progress(None, None), None);
    }

    #[test]
    fn a_fraction_is_its_own_progress() {
        let position = ReadingPosition::Scroll { fraction: 0.25 };

        assert_eq!(progress(Some(position), None), Some(0.25));
    }

    fn paged(pages: u32) -> Metadata {
        Metadata {
            pages: Some(pages),
            ..Metadata::default()
        }
    }

    #[test]
    fn a_page_is_divided_by_the_total() {
        let position = ReadingPosition::Page { page: 50 };

        assert_eq!(progress(Some(position), Some(&paged(200))), Some(0.25));
    }

    #[test]
    fn an_estimated_total_gives_no_progress() {
        let position = ReadingPosition::Page { page: 1 };
        let metadata = paged_metadata((paged(1), true));

        assert_eq!(progress(Some(position), Some(&metadata)), None);
    }

    #[test]
    fn an_epub_adds_the_chapters_before_to_the_fraction() {
        let position = ReadingPosition::Chapter {
            chapter: 3,
            fraction: 0.5,
        };
        let mut metadata = Metadata::default();
        metadata.extra.insert("chapters".to_string(), 10.into());

        assert_eq!(progress(Some(position), Some(&metadata)), Some(0.25));
    }

    #[test]
    fn a_table_position_has_no_progress() {
        let row = ReadingPosition::Row { row: 3 };
        let sheet = ReadingPosition::Sheet { sheet: 1, row: 3 };

        assert_eq!(
            [row, sheet].map(|p| progress(Some(p), Some(&paged(10)))),
            [None, None]
        );
    }

    #[test]
    fn a_position_past_the_end_is_one() {
        let position = ReadingPosition::Page { page: 12 };

        assert_eq!(progress(Some(position), Some(&paged(10))), Some(1.0));
    }

    #[test]
    fn a_zero_total_gives_no_progress() {
        let page = ReadingPosition::Page { page: 1 };
        let chapter = ReadingPosition::Chapter {
            chapter: 1,
            fraction: 0.5,
        };
        let chaptered = |total: u32| {
            let mut metadata = Metadata::default();
            metadata.extra.insert("chapters".to_string(), total.into());
            metadata
        };
        let cases = [
            (page, paged(0)),
            (chapter, chaptered(0)),
            (page, paged(4)),
            (chapter, chaptered(4)),
        ];

        assert_eq!(
            cases.map(|(position, metadata)| progress(Some(position), Some(&metadata))),
            [None, None, Some(0.25), Some(0.125)]
        );
    }
}
