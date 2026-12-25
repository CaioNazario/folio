//! The cover of the book, an image with no page of its own.

use std::io::{self, Seek, Write};

use super::opf::Item;
use super::package::Package;

const HREF: &str = "images/cover.jpg";

/// Writes `jpeg`, when the book has a cover, and returns its manifest item.
pub fn write<W: Write + Seek>(
    jpeg: Option<Vec<u8>>,
    package: &mut Package<W>,
) -> io::Result<Option<Item>> {
    let Some(jpeg) = jpeg else {
        return Ok(None);
    };
    package.add(&format!("EPUB/{HREF}"), &jpeg)?;
    Ok(Some(Item::cover(HREF.to_string())))
}
