//! What a page draws, as boxes.

use hayro_interpret::kurbo::Rect;

use super::strokes::shown_part;
use crate::readers::pdf::glyphs::PageContent;
use crate::readers::pdf::images::PageImage;

/// The box of something drawn on a page.
#[derive(Debug, Clone, Copy)]
pub struct Mark {
    pub area: Rect,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Stroke { straight: bool },
    Image,
}

/// What `page` draws.
pub fn marks_of(page: &PageContent) -> Vec<Mark> {
    let strokes = page.strokes.iter().map(|stroke| Mark {
        area: stroke.area(),
        kind: Kind::Stroke {
            straight: stroke.straight,
        },
    });
    let shown = |image: &PageImage| shown_part(image.area, page.area, page.area);
    let images = page.images.iter().filter_map(shown).map(|area| Mark {
        area,
        kind: Kind::Image,
    });
    strokes.chain(images).collect()
}
