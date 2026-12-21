//! Pixel density between a PNG (`pHYs`, per meter) and a JPEG (`JFIF`, per
//! inch or per centimeter, or the EXIF resolution). The density gives the
//! page size of an image converted to PDF (spec 08).

use exif::{In, Rational, Reader, Tag, Value};
use image::codecs::jpeg::{PixelDensity, PixelDensityUnit};
use png::{PixelDimensions, Unit};

/// A density as the PNG keeps it: pixels per meter, or an aspect ratio when
/// the unit is unspecified.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Density {
    pub x: u32,
    pub y: u32,
    pub unit: Unit,
    /// The pixels per inch as the file declares them, before they were
    /// rounded to whole pixels per meter; the PDF page size uses them.
    pub inch: Option<(f64, f64)>,
}

const INCH_IN_METERS: f64 = 0.0254;

/// The JFIF density of a PNG `pHYs`; none when it does not fit.
pub(super) fn jfif_density(dimensions: PixelDimensions) -> Option<PixelDensity> {
    let (x, y) = (dimensions.xppu, dimensions.yppu);
    if dimensions.unit == Unit::Unspecified {
        return Some(PixelDensity {
            density: (u16::try_from(x).ok()?, u16::try_from(y).ok()?),
            unit: PixelDensityUnit::PixelAspectRatio,
        });
    }
    let dpi = |meter: u32| u16::try_from((f64::from(meter) * INCH_IN_METERS).round() as u64).ok();
    Some(PixelDensity {
        density: (dpi(x)?, dpi(y)?),
        unit: PixelDensityUnit::Inches,
    })
}

/// The density of a JFIF `APP0` payload.
pub(super) fn from_jfif(payload: &[u8]) -> Option<Density> {
    let [units, x_high, x_low, y_high, y_low, ..] =
        *payload.strip_prefix(b"JFIF\0\x01")?.get(1..)?
    else {
        return None;
    };
    let (x, y) = (
        u32::from(u16::from_be_bytes([x_high, x_low])),
        u32::from(u16::from_be_bytes([y_high, y_low])),
    );
    match units {
        1 => per_inch(f64::from(x), f64::from(y)),
        2 => per_meter(x * 100, y * 100),
        _ => Some(Density {
            x,
            y,
            unit: Unit::Unspecified,
            inch: None,
        }),
    }
}

/// The density of the EXIF `tiff`: its `XResolution`, `YResolution` and unit.
pub(super) fn from_exif(tiff: &[u8]) -> Option<Density> {
    let exif = Reader::new().read_raw(tiff.to_vec()).ok()?;
    let rational = |tag| match &exif.get_field(tag, In::PRIMARY)?.value {
        Value::Rational(values) => values.first().map(Rational::to_f64),
        _ => None,
    };
    let (x, y) = (rational(Tag::XResolution)?, rational(Tag::YResolution)?);
    let unit = exif.get_field(Tag::ResolutionUnit, In::PRIMARY);
    match unit.and_then(|field| field.value.get_uint(0)) {
        None | Some(2) => per_inch(x, y),
        Some(3) => per_meter(meters(x * 100.0)?, meters(y * 100.0)?),
        _ => None,
    }
}

/// A density of `x` by `y` pixels per inch.
fn per_inch(x: f64, y: f64) -> Option<Density> {
    let rounded = per_meter(meters(x / INCH_IN_METERS)?, meters(y / INCH_IN_METERS)?)?;
    Some(Density {
        inch: Some((x, y)),
        ..rounded
    })
}

/// `value` rounded to whole pixels per meter; none when it is not a finite
/// number that fits (an EXIF resolution of 1/0 is infinite).
fn meters(value: f64) -> Option<u32> {
    let rounded = value.round();
    let fits = rounded.is_finite() && rounded <= f64::from(u32::MAX);
    fits.then_some(rounded as u32)
}

/// A density of `x` by `y` pixels per meter; none when an axis is 0.
fn per_meter(x: u32, y: u32) -> Option<Density> {
    (x > 0 && y > 0).then_some(Density {
        x,
        y,
        unit: Unit::Meter,
        inch: None,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{jpeg_to_png, png_to_jpeg};
    use crate::images::test_images::app1;
    use exif::experimental::Writer;
    use exif::{Field, In, Rational, Tag, Value};
    use image::codecs::jpeg::{JpegEncoder, PixelDensity, PixelDensityUnit};
    use image::{ExtendedColorType, ImageEncoder};
    use std::io::Cursor;

    fn jpeg_with(density: PixelDensity) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut out, 90);
        encoder.set_pixel_density(density);
        encoder
            .write_image(&[90; 8 * 8 * 3], 8, 8, ExtendedColorType::Rgb8)
            .unwrap();
        out
    }

    fn png_with(dims: Option<png::PixelDimensions>) -> Vec<u8> {
        let mut info = png::Info::with_size(8, 8);
        info.color_type = png::ColorType::Rgb;
        info.bit_depth = png::BitDepth::Eight;
        info.pixel_dims = dims;
        let mut out = Vec::new();
        let encoder = png::Encoder::with_info(&mut out, info).unwrap();
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[90; 8 * 8 * 3]).unwrap();
        writer.finish().unwrap();
        out
    }

    /// The `pHYs` of a PNG as (x, y, unit).
    fn phys(png: &[u8]) -> Option<(u32, u32, png::Unit)> {
        let reader = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
        let dims = reader.info().pixel_dims?;
        Some((dims.xppu, dims.yppu, dims.unit))
    }

    /// The JFIF density of a JPEG as (units, x, y).
    fn jfif(jpeg: &[u8]) -> (u8, u16, u16) {
        let payload = super::super::jpeg_segments::segments(jpeg)
            .into_iter()
            .find(|(marker, _)| *marker == 0xe0)
            .unwrap()
            .1;
        let word = |at: usize| u16::from_be_bytes([payload[at], payload[at + 1]]);
        (payload[7], word(8), word(10))
    }

    fn meters(ppm: u32, unit: png::Unit) -> Option<png::PixelDimensions> {
        Some(png::PixelDimensions {
            xppu: ppm,
            yppu: ppm,
            unit,
        })
    }

    #[test]
    fn png_to_jpg_keeps_density() {
        let png = png_with(meters(11_811, png::Unit::Meter));

        let jpeg = png_to_jpeg(&png).unwrap();

        assert_eq!(jfif(&jpeg), (1, 300, 300));
    }

    #[test]
    fn jpg_to_png_keeps_density() {
        let inches = PixelDensity::dpi(300);
        let centimeters = PixelDensity {
            density: (118, 118),
            unit: PixelDensityUnit::Centimeters,
        };

        let from_inches = jpeg_to_png(&jpeg_with(inches)).unwrap();
        let from_centimeters = jpeg_to_png(&jpeg_with(centimeters)).unwrap();

        assert_eq!(phys(&from_inches), Some((11_811, 11_811, png::Unit::Meter)));
        assert_eq!(
            phys(&from_centimeters),
            Some((11_800, 11_800, png::Unit::Meter))
        );
    }

    #[test]
    fn unitless_density_stays_unitless_both_ways() {
        let ratio = png::PixelDimensions {
            xppu: 2,
            yppu: 1,
            unit: png::Unit::Unspecified,
        };

        let jpeg = png_to_jpeg(&png_with(Some(ratio))).unwrap();
        let png = jpeg_to_png(&jpeg).unwrap();

        assert_eq!(jfif(&jpeg), (0, 2, 1));
        assert_eq!(phys(&png), Some((2, 1, png::Unit::Unspecified)));
    }

    #[test]
    fn jpg_without_jfif_density_takes_it_from_exif() {
        let jpeg = with_exif(&jpeg_with(PixelDensity::default()), &resolution_tiff(72));

        let png = jpeg_to_png(&jpeg).unwrap();

        assert_eq!(phys(&png), Some((2_835, 2_835, png::Unit::Meter)));
    }

    /// A TIFF whose resolution is `dpi` in both axes, in inches.
    fn resolution_tiff(dpi: u32) -> Vec<u8> {
        let rational = || Value::Rational(vec![Rational { num: dpi, denom: 1 }]);
        let fields = [
            (Tag::XResolution, rational()),
            (Tag::YResolution, rational()),
            (Tag::ResolutionUnit, Value::Short(vec![2])),
        ];
        let mut writer = Writer::new();
        let fields: Vec<Field> = fields
            .into_iter()
            .map(|(tag, value)| Field {
                tag,
                ifd_num: In::PRIMARY,
                value,
            })
            .collect();
        fields.iter().for_each(|field| writer.push_field(field));
        let mut out = Cursor::new(Vec::new());
        writer.write(&mut out, false).unwrap();
        out.into_inner()
    }

    fn with_exif(jpeg: &[u8], tiff: &[u8]) -> Vec<u8> {
        super::super::tests::with_segments(jpeg, &[app1(tiff)])
    }
}
