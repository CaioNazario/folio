//! Images (spec 13): what the core reads from the header of a JPEG or PNG
//! without decoding it.

mod exif;
mod header;
mod metadata;
mod png_text;

pub(crate) use exif::{ExifTexts, exif_date, exif_of, read_texts};
use exif::{oriented, read_exif};
use header::read_size;
pub(crate) use metadata::image_metadata;

#[cfg(test)]
pub(crate) mod test_images;

use std::path::Path;

use crate::documents::Format;
use crate::{Error, Result};

/// The most megapixels an image may declare to be opened.
pub const MAX_MEGAPIXELS: u32 = 100;

const MAX_PIXELS: u64 = MAX_MEGAPIXELS as u64 * 1_000_000;

/// Refuses the image at `path` when its header declares more than
/// [`MAX_MEGAPIXELS`]; an unreadable header passes.
pub(crate) fn check_pixel_limit(path: &Path) -> Result<()> {
    read_size(path).map_or(Ok(()), within_limit)
}

/// Refuses the image in `bytes` when its header declares more than
/// [`MAX_MEGAPIXELS`]; an unreadable header passes.
pub(crate) fn check_blob_limit(bytes: &[u8]) -> Result<()> {
    let size = imagesize::blob_size(bytes).ok();
    let size =
        size.and_then(|s| Some((u32::try_from(s.width).ok()?, u32::try_from(s.height).ok()?)));
    size.map_or(Ok(()), within_limit)
}

/// Refuses a size above the pixel limit.
pub(crate) fn within_limit((width, height): (u32, u32)) -> Result<()> {
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(Error::ImageTooLarge {
            max_megapixels: MAX_MEGAPIXELS,
        });
    }
    Ok(())
}

fn is_image(format: Format) -> bool {
    matches!(format, Format::Jpeg | Format::Png)
}

/// Refuses the document at `path` above the pixel limit when it is an
/// image; any other format passes.
pub(crate) fn check_image_limit(path: &Path, format: Format) -> Result<()> {
    if !is_image(format) {
        return Ok(());
    }
    check_pixel_limit(path)
}

/// The size the stage shows the image at `path` with, after the EXIF
/// orientation, refusing it above the pixel limit; `None` when its header
/// cannot be read or it is not an image.
pub(crate) fn displayed_size(path: &Path, format: Format) -> Result<Option<(u32, u32)>> {
    if !is_image(format) {
        return Ok(None);
    }
    let Some((width, height)) = read_size(path) else {
        return Ok(None);
    };
    within_limit((width, height))?;
    let orientation = (format == Format::Jpeg)
        .then(|| read_exif(path).orientation)
        .flatten();
    Ok(Some(oriented(width, height, orientation)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::images::test_images::{jpeg, png_declaring, write};

    fn check(name: &str, bytes: &[u8]) -> Result<()> {
        let dir = tempfile::tempdir().unwrap();
        check_pixel_limit(&write(dir.path(), name, bytes))
    }

    #[test]
    fn png_declaring_exactly_100_megapixels_is_accepted() {
        assert!(check("a.png", &png_declaring(10_000, 10_000)).is_ok());
    }

    #[test]
    fn png_declaring_more_than_100_megapixels_is_refused() {
        let result = check("a.png", &png_declaring(10_001, 10_000));

        assert!(matches!(
            result,
            Err(Error::ImageTooLarge {
                max_megapixels: 100
            })
        ));
    }

    #[test]
    fn png_declaring_50000_by_50000_is_refused_without_decoding() {
        let result = check("a.png", &png_declaring(50_000, 50_000));

        assert!(matches!(
            result,
            Err(Error::ImageTooLarge {
                max_megapixels: 100
            })
        ));
    }

    #[test]
    fn jpeg_above_100_megapixels_is_refused() {
        let result = check("a.jpg", &jpeg(12_000, 9_000, None));

        assert!(matches!(
            result,
            Err(Error::ImageTooLarge {
                max_megapixels: 100
            })
        ));
    }
}
