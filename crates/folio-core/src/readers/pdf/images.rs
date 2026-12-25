//! Raster images drawn on a page: a plain JPEG as it is in the PDF, any
//! other image decoded and encoded as PNG.

use hayro_interpret::hayro_syntax::Filter;
use hayro_interpret::hayro_syntax::object::dict::keys;
use hayro_interpret::hayro_syntax::object::{Array, Dict, Name, Stream};
use hayro_interpret::kurbo::Rect;
use hayro_interpret::{ImageData, LumaData, RasterImage};
use png::{BitDepth, ColorType, Encoder};

/// An image on a page: how many glyphs the page drew before it, its size
/// on the page, its bytes and their MIME type.
#[derive(Debug, Clone, PartialEq)]
pub struct PageImage {
    pub after: usize,
    pub width: f64,
    pub height: f64,
    pub bytes: Vec<u8>,
    pub mime: &'static str,
    /// Where it lands on the page.
    pub area: Rect,
    /// What a reader that cannot show it says instead.
    pub alt: String,
}

/// An image drawn smaller than this, in points on both sides, is a
/// bullet or an ornament, not content.
const MIN_SIDE: f64 = 24.0;

impl PageImage {
    /// Whether the image is too small to be content.
    pub fn is_ornament(&self) -> bool {
        self.width < MIN_SIDE && self.height < MIN_SIDE
    }
}

/// An image with more pixels than this is not decoded, to keep a huge
/// scan from exhausting memory.
const MAX_PIXELS: u64 = 25_000_000;

/// The bytes and MIME type of `image`: a plain JPEG as it is, anything
/// else as PNG; `None` when it is too large or cannot be decoded.
pub fn encode(image: &RasterImage) -> Option<(Vec<u8>, &'static str)> {
    if let Some(jpeg) = jpeg_as_is(image) {
        return Some((jpeg, "image/jpeg"));
    }
    if u64::from(image.width()) * u64::from(image.height()) > MAX_PIXELS {
        return None;
    }
    let mut png = None;
    image.with_rgba(|data, alpha| png = png_of(&data, alpha.as_ref()), None);
    png.map(|png| (png, "image/png"))
}

/// Entries with which the PDF shows an image other than its JPEG: an alpha
/// channel, a mask or a remapping of the colors.
const ALTERING: [&[u8]; 3] = [keys::SMASK, keys::MASK, keys::DECODE];

/// The JPEG of `image` without decoding it, when the PDF draws it as the
/// JPEG says.
fn jpeg_as_is(image: &RasterImage) -> Option<Vec<u8>> {
    let stream = image.stream();
    let dict = stream.dict();
    let plain = stream.filters()[..] == [Filter::DctDecode]
        && rgb_or_gray(dict)
        && !ALTERING.iter().any(|key| dict.contains_key(key));
    plain.then(|| stream.raw_data().into_owned())
}

/// Whether the image is in RGB or gray, the colors any viewer gives a JPEG.
fn rgb_or_gray(dict: &Dict) -> bool {
    if let Some(name) = dict.get::<Name>(keys::COLORSPACE) {
        return [keys::DEVICE_RGB, keys::DEVICE_GRAY].contains(&&*name);
    }
    dict.get::<Array>(keys::COLORSPACE)
        .is_some_and(|space| icc_rgb_or_gray(&space))
}

/// Whether `space` is `[/ICCBased profile]` with one or three components.
/// The profile is left out: a viewer takes the JPEG's colors as sRGB.
fn icc_rgb_or_gray(space: &Array) -> bool {
    let mut items = space.flex_iter();
    let icc = items
        .next::<Name>()
        .is_some_and(|name| &*name == keys::ICC_BASED);
    let components = items
        .next::<Stream>()
        .and_then(|profile| profile.dict().get::<usize>(keys::N));
    icc && matches!(components, Some(1 | 3))
}

fn png_of(data: &ImageData, alpha: Option<&LumaData>) -> Option<Vec<u8>> {
    let (color, pixels) = pixels_of(data, alpha);
    let mut out = Vec::new();
    let mut encoder = Encoder::new(&mut out, data.width(), data.height());
    encoder.set_color(color);
    encoder.set_depth(BitDepth::Eight);
    encoder
        .write_header()
        .ok()?
        .write_image_data(&pixels)
        .ok()?;
    Some(out)
}

/// The PNG color type and the interleaved samples of `data`, with the
/// `alpha` channel when it covers the same pixels.
fn pixels_of(data: &ImageData, alpha: Option<&LumaData>) -> (ColorType, Vec<u8>) {
    let (color, channels, samples) = match data {
        ImageData::Rgb(rgb) => (ColorType::Rgb, 3, &rgb.data),
        ImageData::Luma(luma) => (ColorType::Grayscale, 1, &luma.data),
    };
    let covering = alpha.filter(|a| (a.width, a.height) == (data.width(), data.height()));
    let Some(alpha) = covering else {
        return (color, samples.clone());
    };
    let with_alpha = match color {
        ColorType::Rgb => ColorType::Rgba,
        _ => ColorType::GrayscaleAlpha,
    };
    let pixels = samples.chunks(channels).zip(&alpha.data);
    (
        with_alpha,
        pixels
            .flat_map(|(px, a)| px.iter().chain([a]).copied())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use crate::model::Block;
    use crate::readers::pdf::read_pdf;
    use crate::readers::pdf::test_pdf::{CMYK_JPEG, RGB_JPEG, pdf_with_jpeg};

    const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

    /// The bytes and type of the one image block `pdf` reads as.
    fn only_image(pdf: &[u8]) -> (Vec<u8>, String) {
        let blocks = read_pdf(pdf, None).unwrap().blocks;
        let images: Vec<(Vec<u8>, String)> = blocks
            .into_iter()
            .filter_map(|block| match block {
                Block::Image { bytes, mime, .. } => Some((bytes, mime)),
                _ => None,
            })
            .collect();
        let [image] = <[_; 1]>::try_from(images).expect("one image");
        image
    }

    #[test]
    fn read_pdf_keeps_plain_jpeg_image_as_is() {
        let (bytes, mime) = only_image(&pdf_with_jpeg(RGB_JPEG, "/ColorSpace /DeviceRGB"));

        assert_eq!((mime.as_str(), &bytes[..]), ("image/jpeg", RGB_JPEG));
    }

    #[test]
    fn read_pdf_reencodes_cmyk_jpeg_as_png() {
        let (bytes, mime) = only_image(&pdf_with_jpeg(CMYK_JPEG, "/ColorSpace /DeviceCMYK"));

        assert_eq!((mime.as_str(), &bytes[..8]), ("image/png", PNG_SIGNATURE));
    }

    #[test]
    fn read_pdf_reencodes_jpeg_with_soft_mask_as_png() {
        let pdf = pdf_with_jpeg(RGB_JPEG, "/ColorSpace /DeviceRGB /SMask {mask}");

        let (bytes, mime) = only_image(&pdf);

        assert_eq!((mime.as_str(), &bytes[..8]), ("image/png", PNG_SIGNATURE));
    }

    #[test]
    fn read_pdf_reencodes_jpeg_with_decode_array_as_png() {
        // An inverted image: what the PDF shows is not what the JPEG holds.
        let pdf = pdf_with_jpeg(RGB_JPEG, "/ColorSpace /DeviceRGB /Decode [1 0 1 0 1 0]");

        let (bytes, mime) = only_image(&pdf);

        assert_eq!((mime.as_str(), &bytes[..8]), ("image/png", PNG_SIGNATURE));
    }

    #[test]
    fn read_pdf_reencodes_jpeg_with_color_key_mask_as_png() {
        let pdf = pdf_with_jpeg(RGB_JPEG, "/ColorSpace /DeviceRGB /Mask [0 10 0 10 0 10]");

        let (bytes, mime) = only_image(&pdf);

        assert_eq!((mime.as_str(), &bytes[..8]), ("image/png", PNG_SIGNATURE));
    }

    #[test]
    fn read_pdf_keeps_jpeg_with_rgb_icc_profile_as_is() {
        let pdf = pdf_with_jpeg(RGB_JPEG, "/ColorSpace [/ICCBased {icc}]");

        let (bytes, mime) = only_image(&pdf);

        assert_eq!((mime.as_str(), &bytes[..]), ("image/jpeg", RGB_JPEG));
    }
}
