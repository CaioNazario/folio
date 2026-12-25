//! What goes into the text of a page where the page has it: its images and
//! its tables.

use std::iter::{self, Peekable};
use std::vec::IntoIter;

use super::super::hyphens::Vocabulary;
use super::super::images::PageImage;
use super::super::lists::Part;
use super::super::tables::{PageTable, table_block};
use crate::model::Block;

/// A block and the glyphs of its page drawn before it.
pub struct Placed {
    after: usize,
    block: Block,
}

/// The `images` and `tables` of a page, each already in order, as one list
/// in order; of two that go at the same point, the higher comes first.
pub fn placed_of(
    images: Vec<PageImage>,
    tables: Vec<PageTable>,
    vocabulary: Option<&Vocabulary>,
) -> Vec<Placed> {
    let mut tables = tables.into_iter().peekable();
    let mut placed = Vec::new();
    for image in images {
        let first =
            |table: &PageTable| (table.after, table.region.y0) < (image.after, image.area.y0);
        let before = iter::from_fn(|| tables.next_if(first));
        placed.extend(before.map(|table| table_placed(table, vocabulary)));
        placed.push(image_placed(image));
    }
    placed.extend(tables.map(|table| table_placed(table, vocabulary)));
    placed
}

fn table_placed(table: PageTable, vocabulary: Option<&Vocabulary>) -> Placed {
    Placed {
        after: table.after,
        block: table_block(table, vocabulary),
    }
}

fn image_placed(image: PageImage) -> Placed {
    Placed {
        after: image.after,
        block: Block::Image {
            bytes: image.bytes,
            mime: image.mime.to_string(),
            alt: image.alt,
        },
    }
}

/// The next of `placed` that the page drew by its `glyphs`-th glyph.
pub fn drawn_by(
    placed: &mut Peekable<IntoIter<Placed>>,
    glyphs: usize,
) -> impl Iterator<Item = Part> + '_ {
    iter::from_fn(move || placed.next_if(|next| next.after <= glyphs))
        .map(|next| Part::Block(next.block))
}
