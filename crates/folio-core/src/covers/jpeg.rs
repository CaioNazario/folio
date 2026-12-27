//! The JPEG a cover is saved as.

use image::ExtendedColorType::Rgb8;
use image::ImageEncoder;
use image::codecs::jpeg::JpegEncoder;

/// Small enough to keep one per document, with no visible loss at its size.
const QUALITY: u8 = 85;

/// The largest color profile kept: one is saved per document.
const MAX_ICC_BYTES: usize = 1 << 20;

/// The opaque `rgb` pixels of a `width` × `height` picture as a JPEG, in the
/// colors of the profile `icc` of its source, when it is one for RGB.
pub(super) fn encode(
    rgb: &[u8],
    (width, height): (u32, u32),
    icc: Option<Vec<u8>>,
) -> Option<Vec<u8>> {
    let mut jpeg = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut jpeg, QUALITY);
    if let Some(icc) = icc.filter(|icc| fits(icc)) {
        // The JPEG encoder takes any profile.
        let _ = encoder.set_icc_profile(icc);
    }
    encoder
        .write_image(rgb, width, height, Rgb8)
        .inspect_err(|e| log::warn!("cannot write a cover: {e}"))
        .ok()
        .map(|()| jpeg)
}

/// Whether the profile `icc` can go with the RGB pixels of a cover.
fn fits(icc: &[u8]) -> bool {
    // The color space the profile is for, in its header.
    let space = icc.get(16..20);
    icc.len() <= MAX_ICC_BYTES && space == Some(b"RGB ".as_slice())
}
