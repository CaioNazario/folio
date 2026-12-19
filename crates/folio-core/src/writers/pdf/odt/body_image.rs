//! A picture of the body as the data the template draws it from.

use typst::foundations::{Bytes, IntoValue, Value};

use super::inputs::dictionary;
use crate::readers::VisualImage;
use crate::writers::image_size::image_size;

/// Points per pixel of a picture that brings no size, at 96 dpi.
const POINTS_PER_PIXEL: f64 = 0.75;

/// The size of the picture in points: what its frame gives, with a side
/// the frame leaves out following the proportion of the image.
pub(super) fn size_of(image: &VisualImage) -> (f64, f64) {
    let (pixels_wide, pixels_high) = image_size(&image.bytes).unwrap_or((1, 1));
    let natural = (
        f64::from(pixels_wide) * POINTS_PER_PIXEL,
        f64::from(pixels_high) * POINTS_PER_PIXEL,
    );
    match (image.width, image.height) {
        (Some(width), Some(height)) => (width, height),
        (Some(width), None) => (width, width * natural.1 / natural.0),
        (None, Some(height)) => (height * natural.0 / natural.1, height),
        (None, None) => natural,
    }
}

pub(super) fn image_input(image: &VisualImage, break_before: bool) -> Value {
    let (width, height) = size_of(image);
    dictionary([
        ("kind", "image".into_value()),
        ("break-before", break_before.into_value()),
        ("bytes", Bytes::new(image.bytes.clone()).into_value()),
        ("alt", image.alt.as_str().into_value()),
        ("width", width.into_value()),
        ("height", height.into_value()),
    ])
    .into_value()
}
