//! The metadata segments of a JPEG: the EXIF of `APP1`, the ICC profile of
//! `APP2`. Only the marker segments before the scan are walked.

use super::density::{Density, from_exif, from_jfif};

const SOS: u8 = 0xda;
const EOI: u8 = 0xd9;
const APP0: u8 = 0xe0;
const APP1: u8 = 0xe1;
const APP2: u8 = 0xe2;
const EXIF_HEADER: &[u8] = b"Exif\0\0";
const XMP_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const ICC_HEADER: &[u8] = b"ICC_PROFILE\0";

/// What a JPEG carries besides its pixels.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct JpegMetadata {
    /// The TIFF structure inside `APP1`, as it is in the file.
    pub exif: Option<Vec<u8>>,
    /// The standard XMP packet inside `APP1`.
    pub xmp: Option<Vec<u8>>,
    /// The ICC profile, when its `APP2` chunks are complete and in order.
    pub icc: Option<Vec<u8>>,
    /// The JFIF density, else the EXIF one, else the JFIF aspect ratio.
    pub density: Option<Density>,
}

/// The metadata of the JPEG `bytes`; whatever cannot be walked is skipped.
pub(super) fn read_metadata(bytes: &[u8]) -> JpegMetadata {
    let mut metadata = JpegMetadata::default();
    let mut icc_chunks = Vec::new();
    let mut jfif = None;
    for (marker, payload) in segments(bytes) {
        match marker {
            APP0 => jfif = jfif.or_else(|| from_jfif(payload)),
            APP1 => read_app1(&mut metadata, payload),
            APP2 => icc_chunks.extend(icc_chunk(payload)),
            _ => {}
        }
    }
    metadata.icc = join_icc(icc_chunks);
    metadata.density = pick_density(jfif, metadata.exif.as_deref());
    metadata
}

/// The density with a unit (JFIF, then EXIF), else the JFIF aspect ratio.
fn pick_density(jfif: Option<Density>, exif: Option<&[u8]>) -> Option<Density> {
    let measured = jfif.filter(|density| density.unit == png::Unit::Meter);
    measured.or_else(|| exif.and_then(from_exif)).or(jfif)
}

/// Takes the EXIF or the XMP of an `APP1` payload; the first of each wins.
fn read_app1(metadata: &mut JpegMetadata, payload: &[u8]) {
    if let (Some(tiff), None) = (payload.strip_prefix(EXIF_HEADER), &metadata.exif) {
        metadata.exif = Some(tiff.to_vec());
    }
    if let (Some(xmp), None) = (payload.strip_prefix(XMP_HEADER), &metadata.xmp) {
        metadata.xmp = Some(xmp.to_vec());
    }
}

/// One `APP2` ICC chunk: its sequence number, the declared total and data.
struct IccChunk {
    sequence: u8,
    total: u8,
    data: Vec<u8>,
}

/// The ICC chunk of an `APP2` payload, when it carries one.
fn icc_chunk(payload: &[u8]) -> Option<IccChunk> {
    let rest = payload.strip_prefix(ICC_HEADER)?;
    let [sequence, total, data @ ..] = rest else {
        return None;
    };
    Some(IccChunk {
        sequence: *sequence,
        total: *total,
        data: data.to_vec(),
    })
}

/// The profile of `chunks`, or `None` when they do not cover `1..=total`
/// exactly once each.
fn join_icc(mut chunks: Vec<IccChunk>) -> Option<Vec<u8>> {
    let total = usize::from(chunks.first()?.total);
    chunks.sort_by_key(|chunk| chunk.sequence);
    let complete = chunks.len() == total
        && chunks
            .iter()
            .enumerate()
            .all(|(i, c)| usize::from(c.sequence) == i + 1 && usize::from(c.total) == total);
    let profile: Vec<u8> = chunks.into_iter().flat_map(|c| c.data).collect();
    (complete && !profile.is_empty()).then_some(profile)
}

/// The `(marker, payload)` of each segment up to the scan.
pub(super) fn segments(bytes: &[u8]) -> Vec<(u8, &[u8])> {
    let mut found = Vec::new();
    let mut at = 2;
    while let Some((marker, payload, next)) = segment_at(bytes, at) {
        if marker == SOS || marker == EOI {
            break;
        }
        found.push((marker, payload));
        at = next;
    }
    found
}

/// The segment that starts at `at`: its marker, payload and the offset
/// after. Fill bytes (`0xff`) before the marker are skipped, and the markers
/// without a length (`TEM`, `RSTn`) have an empty payload.
fn segment_at(bytes: &[u8], at: usize) -> Option<(u8, &[u8], usize)> {
    let (marker, after) = marker_at(bytes, at)?;
    if marker == 0x01 || (0xd0..=0xd7).contains(&marker) {
        return Some((marker, &[], after));
    }
    let [high, low] = *bytes.get(after..after + 2)? else {
        return None;
    };
    let end = after + usize::from(u16::from_be_bytes([high, low]));
    Some((marker, bytes.get(after + 2..end)?, end))
}

/// The marker at `at` and the offset after it, past any fill bytes.
fn marker_at(bytes: &[u8], at: usize) -> Option<(u8, usize)> {
    let mut at = at;
    while *bytes.get(at)? == 0xff {
        let marker = *bytes.get(at + 1)?;
        if marker != 0xff {
            return (marker != 0).then_some((marker, at + 2));
        }
        at += 1;
    }
    None
}
