//! Tests of the metadata of images (spec 13).

use serde_json::json;
use uuid::Uuid;

use super::*;
use crate::documents::test_docs::write_doc;
use crate::images::test_images::{Exif, jpeg, png, png_declaring, write};
use crate::workspace::test_env::TestEnv;

const TAKEN: i64 = 1_710_513_000_000; // 2024-03-15T14:30:00Z

fn photo() -> Exif {
    Exif {
        orientation: Some(6),
        make: Some("Canon"),
        model: Some("EOS 5D"),
        date: Some("2024:03:15 14:30:00"),
        gps: false,
        ..Exif::default()
    }
}

fn read(name: &str, bytes: &[u8], format: Format) -> Metadata {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), name, bytes);
    read_metadata(&path, format, Uuid::nil(), MAX_DOCUMENT_BYTES).unwrap()
}

#[test]
fn jpeg_metadata_has_oriented_dimensions_date_and_camera() {
    let metadata = read("a.jpg", &jpeg(4, 3, Some(&photo())), Format::Jpeg);

    assert_eq!(metadata.extra["width"], json!(3));
    assert_eq!(metadata.extra["height"], json!(4));
    assert_eq!(metadata.extra["camera"], json!("Canon EOS 5D"));
    assert_eq!(metadata.created_at, Some(TAKEN));
}

#[test]
fn png_metadata_has_width_and_height_in_extra() {
    let metadata = read("a.png", &png(5, 2), Format::Png);

    assert_eq!(metadata.extra["width"], json!(5));
    assert_eq!(metadata.extra["height"], json!(2));
    assert_eq!(metadata.extra.len(), 2);
}

#[test]
fn jpeg_without_exif_has_dimensions_and_no_date_or_camera() {
    let metadata = read("a.jpg", &jpeg(4, 3, None), Format::Jpeg);

    assert_eq!(metadata.extra["width"], json!(4));
    assert_eq!(metadata.extra.len(), 2);
    assert_eq!(metadata.created_at, None);
}

#[test]
fn gps_in_jpeg_never_reaches_metadata() {
    let exif = Exif {
        gps: true,
        ..photo()
    };

    let metadata = read("a.jpg", &jpeg(4, 3, Some(&exif)), Format::Jpeg);

    let text = serde_json::to_string(&metadata).unwrap().to_lowercase();
    assert!(
        !["gps", "latitude", "longitude"]
            .iter()
            .any(|k| text.contains(k))
    );
    assert_eq!(metadata.extra.len(), 3);
}

#[test]
fn image_metadata_is_empty_not_error_when_header_is_corrupt() {
    let metadata = read("a.jpg", b"\xff\xd8\xff\x01garbage", Format::Jpeg);

    assert_eq!(metadata, Metadata::default());
}

#[test]
fn image_above_pixel_limit_still_has_metadata_dimensions() {
    let metadata = read("a.png", &png_declaring(50_000, 50_000), Format::Png);

    assert_eq!(metadata.extra["width"], json!(50_000));
    assert_eq!(metadata.extra["height"], json!(50_000));
}

#[test]
fn image_above_the_byte_limit_still_reads_header_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "a.png", &png(3, 2));

    let metadata = read_metadata(&path, Format::Png, Uuid::nil(), 10).unwrap();

    assert_eq!(metadata.extra["width"], json!(3));
}

#[test]
fn image_metadata_is_cached_and_reextracted_when_file_changes() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let path = write_doc(&workspace, "Foto.jpg", &jpeg(4, 3, None));
    let id = workspace.index_file(&path).unwrap().unwrap().id;
    let first = workspace.document_metadata(id).unwrap().unwrap();
    std::fs::write(path.resolve(workspace.root()), jpeg(8, 6, Some(&photo()))).unwrap();

    let again = workspace.document_metadata(id).unwrap().unwrap();

    assert_eq!(first.extra["width"], json!(4));
    assert_eq!(again.extra["width"], json!(6));
}

#[cfg(unix)]
#[test]
fn an_image_that_cannot_be_opened_keeps_no_metadata() {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let path = write_doc(&workspace, "Foto.png", &png(3, 2));
    let id = workspace.index_file(&path).unwrap().unwrap().id;
    let full = path.resolve(workspace.root());
    let mode = |mode| std::fs::set_permissions(&full, Permissions::from_mode(mode)).unwrap();

    mode(0o000);
    let closed = workspace.document_metadata(id);
    mode(0o600);
    let reopened = workspace.document_metadata(id).unwrap().unwrap();

    assert!(
        matches!(&closed, Err(Error::Io { path: failed, .. }) if *failed == full),
        "{closed:?}"
    );
    // The same size and date as before: an empty entry kept by the failure
    // would still be answered here.
    assert_eq!(reopened.extra["width"], json!(3));
    assert_eq!(reopened.extra["height"], json!(2));
}
