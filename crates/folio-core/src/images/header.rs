//! The dimensions an image declares in its header.

use std::path::Path;

/// The `(width, height)` the header of the image at `path` declares, as
/// stored (before the EXIF orientation); `None` when it cannot be read.
pub(crate) fn read_size(path: &Path) -> Option<(u32, u32)> {
    let size = imagesize::size(path).ok()?;
    Some((
        u32::try_from(size.width).ok()?,
        u32::try_from(size.height).ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::images::test_images::{jpeg, png, write};

    #[test]
    fn png_header_gives_width_and_height() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "a.png", &png(3, 2));

        assert_eq!(read_size(&path), Some((3, 2)));
    }

    #[test]
    fn jpeg_header_gives_width_and_height() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "a.jpg", &jpeg(4, 7, None));

        assert_eq!(read_size(&path), Some((4, 7)));
    }

    #[test]
    fn truncated_png_header_gives_no_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "a.png", &png(3, 2)[..18]);

        assert_eq!(read_size(&path), None);
    }

    #[test]
    fn corrupt_jpeg_gives_no_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let path = write(dir.path(), "a.jpg", b"\xff\xd8\xff\x01garbage");

        assert_eq!(read_size(&path), None);
    }
}
