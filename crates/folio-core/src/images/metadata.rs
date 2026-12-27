//! The metadata of a JPEG or PNG, read from its header by path (spec 13).

use std::fs::File;
use std::io;
use std::path::Path;

use serde_json::json;

use super::exif::{oriented, read_exif};
use super::header::read_size;
use super::png_text::{PngText, read_text};
use crate::documents::Format;
use crate::model::Metadata;

/// The metadata of the image at `path`: none of it when the header cannot
/// be understood. It does not depend on the limits that refuse to open an
/// image. A file that does not open is an error, so that the emptiness of a
/// passing failure is never kept.
pub(crate) fn image_metadata(path: &Path, format: Format) -> io::Result<Metadata> {
    File::open(path)?;
    let Some((width, height)) = read_size(path) else {
        return Ok(Metadata::default());
    };
    if format == Format::Png {
        return Ok(png_metadata(path, width, height));
    }
    Ok(jpeg_metadata(path, width, height))
}

fn jpeg_metadata(path: &Path, width: u32, height: u32) -> Metadata {
    let facts = read_exif(path);
    let (width, height) = oriented(width, height, facts.orientation);
    let mut metadata = sized(width, height);
    metadata.created_at = facts.taken_at;
    if let Some(camera) = facts.camera {
        metadata.extra.insert("camera".into(), json!(camera));
    }
    metadata
}

fn png_metadata(path: &Path, width: u32, height: u32) -> Metadata {
    let PngText { title, author } = read_text(path);
    Metadata {
        title,
        author,
        ..sized(width, height)
    }
}

fn sized(width: u32, height: u32) -> Metadata {
    let mut metadata = Metadata::default();
    metadata.extra.insert("width".into(), json!(width));
    metadata.extra.insert("height".into(), json!(height));
    metadata
}
