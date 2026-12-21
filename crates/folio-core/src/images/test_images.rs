//! Images built from bytes in the tests, with no binary files in the repo.

use std::path::{Path, PathBuf};

/// Writes `bytes` as `name` in `dir`.
pub fn write(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// A signature and an `IHDR` declaring `width` x `height`, and nothing
/// else: no pixel data exists to decode (the CRC is not checked).
pub fn png_declaring(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = PNG_SIGNATURE.to_vec();
    bytes.extend_from_slice(&13u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0]);
    bytes.extend_from_slice(&[0; 4]);
    bytes
}

/// A real, tiny PNG with the given text chunks (`tEXt` and `iTXt`).
pub fn png_with_text(
    width: u32,
    height: u32,
    latin1: &[(&str, &str)],
    utf8: &[(&str, &str)],
) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    for (key, text) in latin1 {
        encoder
            .add_text_chunk(key.to_string(), text.to_string())
            .unwrap();
    }
    for (key, text) in utf8 {
        encoder
            .add_itxt_chunk(key.to_string(), text.to_string())
            .unwrap();
    }
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![0; (width * height) as usize])
        .unwrap();
    writer.finish().unwrap();
    bytes
}

/// A real, tiny PNG.
pub fn png(width: u32, height: u32) -> Vec<u8> {
    png_with_text(width, height, &[], &[])
}

/// What the EXIF segment of a test JPEG says.
#[derive(Default, Clone)]
pub struct Exif {
    pub orientation: Option<u16>,
    pub make: Option<&'static str>,
    pub model: Option<&'static str>,
    pub date: Option<&'static str>,
    pub description: Option<&'static str>,
    pub artist: Option<&'static str>,
    pub gps: bool,
}

/// A JPEG with a `SOF0` of `width` x `height` and, when given, an EXIF
/// segment; it has no scan data.
pub fn jpeg(width: u16, height: u16, exif: Option<&Exif>) -> Vec<u8> {
    let mut bytes = vec![0xff, 0xd8];
    if let Some(exif) = exif {
        bytes.extend(app1(&tiff(exif)));
    }
    bytes.extend_from_slice(&[0xff, 0xc0, 0, 17, 8]);
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&[3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1]);
    bytes.extend_from_slice(&[0xff, 0xd9]);
    bytes
}

/// An APP1 segment around `tiff`, as EXIF is stored in a JPEG.
pub fn app1(tiff: &[u8]) -> Vec<u8> {
    let length = (2 + 6 + tiff.len()) as u16;
    let mut bytes = vec![0xff, 0xe1];
    bytes.extend_from_slice(&length.to_be_bytes());
    bytes.extend_from_slice(b"Exif\0\0");
    bytes.extend_from_slice(tiff);
    bytes
}

const ASCII: u16 = 2;
const SHORT: u16 = 3;
const LONG: u16 = 4;
const RATIONAL: u16 = 5;

/// A little-endian TIFF with the IFD0 (orientation, make, model), the Exif
/// IFD (date) and the GPS IFD the `exif` asks for.
pub fn tiff(exif: &Exif) -> Vec<u8> {
    let mut tail = Tail {
        ifd0_len: ifd0_len(exif),
        ..Tail::default()
    };
    let mut ifd0 = Vec::new();
    if let Some(value) = exif.orientation {
        ifd0.push(entry(0x0112, SHORT, 1, u32::from(value)));
    }
    ifd0.extend(exif.description.map(|s| tail.ascii(0x010e, s)));
    ifd0.extend(exif.artist.map(|s| tail.ascii(0x013b, s)));
    ifd0.extend(exif.make.map(|s| tail.ascii(0x010f, s)));
    ifd0.extend(exif.model.map(|s| tail.ascii(0x0110, s)));
    ifd0.extend(exif.date.map(|date| tail.date_ifd(date)));
    ifd0.extend(exif.gps.then(|| tail.gps_ifd()));
    tail.finish(ifd0)
}

/// The size of IFD0 for the tags `exif` has: offsets in the tail depend
/// on it.
fn ifd0_len(exif: &Exif) -> usize {
    let present = [
        exif.orientation.is_some(),
        exif.make.is_some(),
        exif.model.is_some(),
        exif.description.is_some(),
        exif.artist.is_some(),
        exif.date.is_some(),
        exif.gps,
    ];
    2 + 12 * present.iter().filter(|p| **p).count() + 4
}

type Entry = [u8; 12];

fn entry(tag: u16, kind: u16, count: u32, value: u32) -> Entry {
    let mut bytes = [0; 12];
    bytes[0..2].copy_from_slice(&tag.to_le_bytes());
    bytes[2..4].copy_from_slice(&kind.to_le_bytes());
    bytes[4..8].copy_from_slice(&count.to_le_bytes());
    bytes[8..12].copy_from_slice(&value.to_le_bytes());
    bytes
}

fn ifd_bytes(entries: &[Entry]) -> Vec<u8> {
    let mut bytes = (entries.len() as u16).to_le_bytes().to_vec();
    entries.iter().for_each(|e| bytes.extend_from_slice(e));
    bytes.extend_from_slice(&[0; 4]);
    bytes
}

/// What follows IFD0 in the TIFF: values that do not fit in an entry and
/// the sub-IFDs. Offsets are absolute, so IFD0 must have a known size.
#[derive(Default)]
struct Tail {
    bytes: Vec<u8>,
    ifd0_len: usize,
}

impl Tail {
    fn push(&mut self, data: &[u8]) -> u32 {
        let offset = 8 + self.ifd0_len + self.bytes.len();
        self.bytes.extend_from_slice(data);
        offset as u32
    }

    fn ascii(&mut self, tag: u16, text: &str) -> Entry {
        let mut data = text.as_bytes().to_vec();
        data.push(0);
        let count = data.len() as u32;
        let offset = self.push(&data);
        entry(tag, ASCII, count, offset)
    }

    fn rationals(&mut self, tag: u16, count: u32) -> Entry {
        let data: Vec<u8> = (0..count)
            .flat_map(|i| [i + 1, 1])
            .flat_map(u32::to_le_bytes)
            .collect();
        let offset = self.push(&data);
        entry(tag, RATIONAL, count, offset)
    }

    fn date_ifd(&mut self, date: &str) -> Entry {
        let sub = vec![self.ascii(0x9003, date)];
        self.sub_ifd(0x8769, sub)
    }

    fn gps_ifd(&mut self) -> Entry {
        let sub = vec![
            self.ascii(0x0001, "S"),
            self.rationals(0x0002, 3),
            self.ascii(0x0003, "W"),
            self.rationals(0x0004, 3),
        ];
        self.sub_ifd(0x8825, sub)
    }

    fn sub_ifd(&mut self, tag: u16, entries: Vec<Entry>) -> Entry {
        let offset = self.push(&ifd_bytes(&entries));
        entry(tag, LONG, 1, offset)
    }

    fn finish(self, ifd0: Vec<Entry>) -> Vec<u8> {
        let mut bytes = b"II*\0\x08\0\0\0".to_vec();
        bytes.extend(ifd_bytes(&ifd0));
        bytes.extend(self.bytes);
        bytes
    }
}

/// A real, decodable JPEG of a gradient, so every pixel differs.
pub fn real_jpeg(width: u32, height: u32) -> Vec<u8> {
    let pixels = image::RgbImage::from_fn(width, height, |x, y| {
        image::Rgb([(x * 7) as u8, (y * 5) as u8, (x + y) as u8])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(pixels)
        .write_to(&mut out, image::ImageFormat::Jpeg)
        .unwrap();
    out.into_inner()
}
