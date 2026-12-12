//! The pictures of an RTF (spec 15): a `\pict` with `\pngblip` or
//! `\jpegblip`, in hex digits or after a `\binN`, becomes an image; one
//! past 10 MB is dropped as it is read.

use crate::display::IMAGE_LIMIT;
use crate::model::Block;
use crate::readers::image_mime;

/// The picture being read.
#[derive(Debug, Default)]
pub struct Picture {
    /// The type `\pngblip` or `\jpegblip` declares; `None` for any other.
    mime: Option<&'static str>,
    bytes: Vec<u8>,
    /// Whether the picture passed [`IMAGE_LIMIT`]: its bytes are let go.
    too_large: bool,
    /// The first hex digit of a byte whose second has not come yet.
    half: Option<u8>,
    /// The name of the shape property being read (`\sn`).
    pub property: String,
    /// The text of `wzDescription`.
    pub alt: String,
}

impl Picture {
    /// The type of the picture, from its control word.
    pub fn kind(&mut self, word: &str) {
        self.mime = match word {
            "pngblip" => Some("image/png"),
            "jpegblip" => Some("image/jpeg"),
            _ => return,
        };
    }

    /// Hex digits of the picture; anything else between them is ignored.
    pub fn hex(&mut self, text: &[u8]) {
        for digit in text.iter().filter_map(|c| char::from(*c).to_digit(16)) {
            let digit = digit as u8;
            match self.half.take() {
                Some(high) => self.keep(&[high << 4 | digit]),
                None => self.half = Some(digit),
            }
        }
    }

    /// The bytes after a `\binN`.
    pub fn binary(&mut self, data: &[u8]) {
        self.keep(data);
    }

    /// Keeps `bytes`, unless the picture passes [`IMAGE_LIMIT`].
    fn keep(&mut self, bytes: &[u8]) {
        if self.too_large {
            return;
        }
        if (self.bytes.len() + bytes.len()) as u64 > IMAGE_LIMIT {
            self.too_large = true;
            self.bytes = Vec::new();
            return;
        }
        self.bytes.extend_from_slice(bytes);
    }

    /// The image read, if it is a PNG or a JPEG its signature confirms.
    pub fn take(&mut self) -> Option<Block> {
        let picture = std::mem::take(self);
        let mime = picture
            .mime
            .filter(|mime| image_mime(&picture.bytes) == Some(mime))?;
        Some(Block::Image {
            bytes: picture.bytes,
            mime: mime.into(),
            alt: picture.alt.trim().to_string(),
        })
    }
}
