//! JPG ↔ PNG: the decoded pixels and the metadata, published as they are
//! (spec 08, "Metadados de imagem"); and JPG, PNG → PDF: one page with the
//! image as it is (spec 08, "Imagem → PDF").

use std::path::PathBuf;

use super::write::publish_bytes;
use super::{Control, Stage, derivative_name};
use crate::documents::{Document, Format};
use crate::images::{MAX_MEGAPIXELS, check_blob_limit};
use crate::readers::ReadError;
use crate::workspace::Workspace;
use crate::writers::{ImageWriteError, jpeg_to_pdf, jpeg_to_png, png_to_jpeg, png_to_pdf};
use crate::{Error, Result};

impl Workspace {
    /// Publishes the `target` image of the image `bytes` next to `original`;
    /// only the pairs of spec 08 exist. The pixel limit is checked on the
    /// header before decoding (a header that cannot be read passes, and the
    /// decoder's own limits then refuse an image too big to allocate); the
    /// bytes are freed before the derivative is published.
    pub(super) fn publish_image(
        &self,
        original: &Document,
        bytes: Vec<u8>,
        target: Format,
        control: &Control,
    ) -> Result<PathBuf> {
        if control.is_cancelled() {
            return Err(Error::ConversionCancelled(original.id));
        }
        let convert = converter(original.format, target)
            .ok_or(Error::ConversionUnavailable(original.id, target))?;
        check_blob_limit(&bytes)?;
        let converted = convert(bytes).map_err(|e| image_error(original, e))?;
        control.report(Stage::Writing, None);
        let full = original.path.resolve(self.root());
        let dir = full.parent().unwrap_or(self.root());
        let name = derivative_name(original, target);
        publish_bytes(self.tmp_dir(), dir, &name, &converted, control)
            .map_err(|failure| failure.into_error(original.id))
    }
}

/// The writer of the image pair `source` → `target`; none outside the pairs.
fn converter(source: Format, target: Format) -> Option<ImageWriter> {
    match (source, target) {
        (Format::Jpeg, Format::Png) => Some(|bytes| jpeg_to_png(&bytes)),
        (Format::Png, Format::Jpeg) => Some(|bytes| png_to_jpeg(&bytes)),
        (Format::Jpeg, Format::Pdf) => Some(jpeg_to_pdf),
        (Format::Png, Format::Pdf) => Some(png_to_pdf),
        _ => None,
    }
}

/// A writer of one image format from the bytes of another.
type ImageWriter = fn(Vec<u8>) -> std::result::Result<Vec<u8>, ImageWriteError>;

/// The error of converting `original` that `failure` is.
fn image_error(original: &Document, failure: ImageWriteError) -> Error {
    match failure {
        ImageWriteError::Read(reason) => Error::read(original.id, ReadError::Failed(reason)),
        ImageWriteError::Write(reason) => Error::write(original.id, &reason),
        ImageWriteError::TooLarge => Error::ImageTooLarge {
            max_megapixels: MAX_MEGAPIXELS,
        },
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use uuid::Uuid;

    use crate::documents::Format;
    use crate::documents::test_docs::write_doc;
    use crate::images::test_images::{jpeg, real_jpeg};
    use crate::workspace::Workspace;
    use crate::workspace::test_env::TestEnv;
    use crate::{Error, conversion::Control};

    fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
        let path = write_doc(workspace, path, content);
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn jpg_above_100_megapixels_fails_with_image_too_large() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Foto.jpg", &jpeg(20_000, 20_000, None));

        let result = workspace.convert(id, Format::Png, None);

        assert!(matches!(
            result,
            Err(Error::ImageTooLarge {
                max_megapixels: 100
            })
        ));
        assert!(!workspace.root().join("Foto.png").exists());
    }

    #[test]
    fn corrupt_jpg_fails_with_read_failed() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let mut bytes = real_jpeg(16, 12);
        bytes.truncate(60);
        let id = indexed(&workspace, "Foto.jpg", &bytes);

        let result = workspace.convert(id, Format::Png, None);

        assert!(matches!(result, Err(Error::ReadFailed(_))));
        assert!(!workspace.root().join("Foto.png").exists());
    }

    #[test]
    fn converting_jpg_to_png_publishes_png_and_records_converted_to() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Foto.jpg", &real_jpeg(16, 12));

        let derivative = workspace.convert(id, Format::Png, None).unwrap();

        assert_eq!(derivative.path.display(), "Foto.png");
        let written = fs::read(workspace.root().join("Foto.png")).unwrap();
        assert_eq!(&written[1..4], b"PNG");
        let link = workspace.converted_from(derivative.id).unwrap().unwrap();
        let formats = (link.document.id, link.source_format, link.target_format);
        assert_eq!(formats, (id, Format::Jpeg, Format::Png));
    }

    #[test]
    fn converting_jpg_to_pdf_publishes_pdf_and_records_converted_to() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Foto.jpg", &real_jpeg(16, 12));

        let derivative = workspace.convert(id, Format::Pdf, None).unwrap();

        assert_eq!(derivative.path.display(), "Foto.pdf");
        let written = fs::read(workspace.root().join("Foto.pdf")).unwrap();
        assert_eq!(&written[..5], b"%PDF-");
        let link = workspace.converted_from(derivative.id).unwrap().unwrap();
        let formats = (link.document.id, link.source_format, link.target_format);
        assert_eq!(formats, (id, Format::Jpeg, Format::Pdf));
    }

    #[test]
    fn converting_jpg_cancelled_before_decoding_publishes_nothing() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "Foto.jpg", &real_jpeg(16, 12));
        let control = Control::silent();
        control.cancel();

        let result = workspace.convert_with(id, Format::Png, None, &control);

        assert!(matches!(result, Err(Error::ConversionCancelled(got)) if got == id));
        assert!(!workspace.root().join("Foto.png").exists());
    }

    #[test]
    fn converting_png_to_jpg_publishes_jpg_and_records_converted_to() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let mut png = std::io::Cursor::new(Vec::new());
        let pixels = image::RgbImage::from_pixel(16, 12, image::Rgb([9, 99, 199]));
        pixels.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let id = indexed(&workspace, "Foto.png", png.get_ref());

        let derivative = workspace.convert(id, Format::Jpeg, None).unwrap();

        assert_eq!(derivative.path.display(), "Foto.jpg");
        let written = fs::read(workspace.root().join("Foto.jpg")).unwrap();
        assert_eq!(&written[..2], &[0xff, 0xd8]);
        let link = workspace.converted_from(derivative.id).unwrap().unwrap();
        let formats = (link.document.id, link.source_format, link.target_format);
        assert_eq!(formats, (id, Format::Png, Format::Jpeg));
    }

    #[test]
    fn image_conversion_outside_the_pairs_is_unavailable() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let jpeg = real_jpeg(16, 12);
        let path = write_doc(&workspace, "Foto.jpg", &jpeg);
        let document = workspace.index_file(&path).unwrap().unwrap();

        let result = workspace.publish_image(&document, jpeg, Format::Jpeg, &Control::silent());

        assert!(matches!(
            result,
            Err(Error::ConversionUnavailable(id, Format::Jpeg)) if id == document.id
        ));
    }
}
