//! The size an image has for its codec, which is what the decoder reserves
//! memory for, whatever `/Width` and `/Height` say. A JPEG needs none of this:
//! the renderer cuts it to the dictionary's size.

use hayro_interpret::hayro_syntax::object::{Array, Dict, Name, Object, Stream};

use super::pdf_unfilter::unfiltered;
use crate::images::within_limit;

/// The marker that opens a JPEG 2000 codestream, followed by its size marker.
const JPX_SIZE: [u8; 4] = [0xff, 0x4f, 0xff, 0x51];
/// The most components a JPEG 2000 cover image may have: CMYK and alpha. The
/// decoder reserves a plane for each.
const MAX_JPX_COMPONENTS: u32 = 5;
/// The most tiles it may be cut into, each with structures of its own: a
/// picture at the pixel limit in tiles of 100 × 100 has this many.
const MAX_JPX_TILES: u64 = 10_000;
/// The type of the JBIG2 segment with the size of the page.
const JBIG2_PAGE: u8 = 48;
/// The type of the JBIG2 segment with the last row of a stripe.
const JBIG2_STRIPE_END: u8 = 50;
/// The width of a CCITT image whose parameters do not say.
const CCITT_COLUMNS: u32 = 1728;

/// Whether the codec of `stream` would reserve more than a picture at the
/// limit, `height` being the one of the dictionary.
pub(super) fn too_big_inside(stream: &Stream, height: u32) -> bool {
    let filters = filters(stream);
    let found = |names: [&[u8]; 2]| {
        filters
            .iter()
            .position(|filter| names.contains(&filter.as_slice()))
    };
    if let Some(at) = found([b"CCITTFaxDecode", b"CCF"]) {
        return within_limit((columns(stream, at), height)).is_err();
    }
    let jpx = found([b"JPXDecode", b"JPXDecode"]);
    let Some(at) = jpx.or_else(|| found([b"JBIG2Decode", b"JBIG2Decode"])) else {
        return false;
    };
    codestream_too_big(stream, &filters[..at], jpx.is_some(), height)
}

/// Whether the JPEG 2000 (`jpx`) or JBIG2 data behind the filters `before`
/// declares more than the limit. What cannot be read here is left to the
/// decoder, which mostly refuses it too: it is no reason to lose the cover of
/// an ordinary scan.
fn codestream_too_big(stream: &Stream, before: &[Vec<u8>], jpx: bool, height: u32) -> bool {
    let data = stream.raw_data();
    let Some(data) = unfiltered(&data, before) else {
        return false;
    };
    if jpx {
        jpx_too_big(&data)
    } else {
        jbig2_too_big(&data, height)
    }
}

/// The `/Columns` of the CCITT filter at `at` in the filters of `stream`.
fn columns(stream: &Stream, at: usize) -> u32 {
    let columns = parameters(stream, at).and_then(|parms| parms.get::<u32>(b"Columns".as_slice()));
    columns.unwrap_or(CCITT_COLUMNS)
}

/// The parameters of the filter at `at`: the only ones, or those of its place.
fn parameters<'a>(stream: &Stream<'a>, at: usize) -> Option<Dict<'a>> {
    let dict = stream.dict();
    let keys = [b"DecodeParms".as_slice(), b"DP"];
    let one = keys.iter().find_map(|key| dict.get::<Dict>(*key));
    if one.is_some() {
        return one;
    }
    let many = keys.iter().find_map(|key| dict.get::<Array>(*key))?;
    match many.iter::<Object>().nth(at)? {
        Object::Dict(parms) => Some(parms),
        _ => None,
    }
}

fn filters(stream: &Stream) -> Vec<Vec<u8>> {
    let dict = stream.dict();
    let keys = [b"Filter".as_slice(), b"F"];
    let one = keys.iter().find_map(|key| dict.get::<Name>(*key));
    if let Some(name) = one {
        return vec![name.as_ref().to_vec()];
    }
    let many = keys.iter().find_map(|key| dict.get::<Array>(*key));
    let names = many.iter().flat_map(|array| array.iter::<Name>());
    names.map(|name| name.as_ref().to_vec()).collect()
}

/// Every size marker counts: a copy of one elsewhere in the file must not
/// hide the real one.
fn jpx_too_big(data: &[u8]) -> bool {
    let mut markers = data.windows(JPX_SIZE.len()).enumerate();
    markers.any(|(at, window)| window == JPX_SIZE && marker_too_big(data, at))
}

/// Whether the size marker at `at` says too many pixels, components or tiles.
fn marker_too_big(data: &[u8], at: usize) -> bool {
    // The marker, its length and the capabilities come first; then the size,
    // the image origin, the tile size and the tile origin.
    let Some(size) = size_at(data, at + 8) else {
        return false;
    };
    let components = data.get(at + 40..at + 42);
    let components = components.and_then(|bytes| bytes.try_into().ok());
    within_limit(size).is_err()
        || components.is_some_and(|c| u32::from(u16::from_be_bytes(c)) > MAX_JPX_COMPONENTS)
        || tiles(data, at, size).is_some_and(|tiles| tiles > MAX_JPX_TILES)
}

fn tiles(data: &[u8], at: usize, (width, height): (u32, u32)) -> Option<u64> {
    let (tile_width, tile_height) = size_at(data, at + 24)?;
    if tile_width == 0 || tile_height == 0 {
        return None;
    }
    let across = width.div_ceil(tile_width);
    Some(u64::from(across) * u64::from(height.div_ceil(tile_height)))
}

/// The width and height written at `at`, in big endian.
fn size_at(data: &[u8], at: usize) -> Option<(u32, u32)> {
    Some((u32_at(data, at)?, u32_at(data, at + 4)?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    bytes.try_into().ok().map(u32::from_be_bytes)
}

/// Whether a page of the JBIG2 `data` is above the limit. A page that does not
/// say its height ends where its last stripe does, or is as high as the
/// `height` of the dictionary.
fn jbig2_too_big(data: &[u8], height: u32) -> bool {
    let ends = segments(data).filter(|(kind, ..)| *kind == JBIG2_STRIPE_END);
    let last = ends.filter_map(|(_, start, _)| u32_at(data, start)).max();
    let unknown = last.map_or(height, |row| row.saturating_add(1));
    let mut pages = segments(data).filter(|(kind, ..)| *kind == JBIG2_PAGE);
    pages.any(|(_, start, _)| page_too_big(data, start, unknown))
}

/// The segments of the JBIG2 `data`, as far as they read.
fn segments(data: &[u8]) -> impl Iterator<Item = (u8, usize, usize)> {
    std::iter::successors(segment(data, 0), |(_, start, length)| {
        segment(data, start.checked_add(*length)?)
    })
}

fn page_too_big(data: &[u8], at: usize, height: u32) -> bool {
    let Some((width, own)) = size_at(data, at) else {
        return false;
    };
    let height = if own == u32::MAX { height } else { own };
    within_limit((width, height)).is_err()
}

/// The type of the segment whose header is at `at`, and where its data starts
/// and how long it is (ITU-T T.88, 7.2).
fn segment(data: &[u8], at: usize) -> Option<(u8, usize, usize)> {
    let number = u32_at(data, at)?;
    let flags = *data.get(at + 4)?;
    let (referred, mut next) = referred_count(data, at + 5)?;
    let number_size = match number {
        0..=256 => 1,
        257..=65_536 => 2,
        _ => 4,
    };
    next = next.checked_add(referred.checked_mul(number_size)?)?;
    next = next.checked_add(if flags & 0x40 == 0 { 1 } else { 4 })?;
    let length = u32_at(data, next)?;
    if length == u32::MAX {
        return None;
    }
    Some((flags & 0x3f, next + 4, usize::try_from(length).ok()?))
}

/// How many segments the one at `at` refers to, and where that field ends.
fn referred_count(data: &[u8], at: usize) -> Option<(usize, usize)> {
    let short = *data.get(at)? >> 5;
    if short < 7 {
        return Some((usize::from(short), at + 1));
    }
    let count = usize::try_from(u32_at(data, at)? & 0x1fff_ffff).ok()?;
    // A retention bit for this segment and for each one it refers to.
    Some((count, at.checked_add(4 + (count + 1).div_ceil(8))?))
}
