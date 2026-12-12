//! The files of a book a chapter needs, read from the package (spec 14):
//! images, embedded as `data:` within the limits of the Markdown images
//! (spec 07), and style sheets.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::fonts::{FONT_LIMIT, Fonts, font_mime};
use super::package::resolve;
use crate::display::{DOCUMENT_IMAGES_LIMIT, IMAGE_LIMIT, ImageOutcome, Unshown};
use crate::readers::{Package, image_mime};

/// The files of one chapter, keeping its running total of images.
pub struct BookFiles<'p, 'a> {
    package: &'p mut Package<'a>,
    fonts: &'p Fonts,
    embedded: u64,
}

impl<'p, 'a> BookFiles<'p, 'a> {
    pub fn new(package: &'p mut Package<'a>, fonts: &'p Fonts) -> Self {
        Self {
            package,
            fonts,
            embedded: 0,
        }
    }

    /// What the image at `url`, relative to the file at `base`, becomes.
    pub fn image(&mut self, base: &str, url: &str) -> ImageOutcome {
        let embedded = resolve(base, url).ok_or(Unshown::Missing);
        embedded
            .and_then(|path| self.embed(&path))
            .unwrap_or_else(|reason| ImageOutcome::Placeholder { reason, link: None })
    }

    /// The text of the file at `path`, if the package has it.
    pub fn text(&mut self, path: &str) -> Option<String> {
        let bytes = self.package.bytes(path).ok().flatten()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// What a `url(…)` of the CSS at `base` becomes: the image or the font
    /// it points to as a `data:` URL, or `None`.
    pub fn css_url(&mut self, base: &str, url: &str) -> Option<String> {
        let path = resolve(base, url)?;
        let bytes = self.package.bytes(&path).ok().flatten()?;
        let bytes = self.fonts.plain(&path, bytes)?;
        if let Some(mime) = font_mime(&bytes) {
            return (bytes.len() as u64 <= FONT_LIMIT).then(|| data_url(mime, &bytes));
        }
        match self.check(bytes) {
            Ok(ImageOutcome::Embedded { mime, bytes }) => Some(data_url(mime, &bytes)),
            _ => None,
        }
    }

    fn embed(&mut self, path: &str) -> Result<ImageOutcome, Unshown> {
        let bytes = self.package.bytes(path).ok().flatten();
        self.check(bytes.ok_or(Unshown::Missing)?)
    }

    /// The image `bytes`, if within the limits and recognized.
    fn check(&mut self, bytes: Vec<u8>) -> Result<ImageOutcome, Unshown> {
        let size = bytes.len() as u64;
        if size > IMAGE_LIMIT || self.embedded + size > DOCUMENT_IMAGES_LIMIT {
            return Err(Unshown::TooLarge);
        }
        let mime = image_mime(&bytes).ok_or(Unshown::Unsupported)?;
        self.embedded += size;
        Ok(ImageOutcome::Embedded { mime, bytes })
    }
}

/// `bytes` of type `mime` as a `data:` URL.
pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", STANDARD.encode(bytes))
}
