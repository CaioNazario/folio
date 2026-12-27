//! Image data written by hand, each saying a size of its own.

/// The header of a JPEG 2000 codestream of `size`, with no tile: in `tile`
/// pieces, each pixel made of `components` samples.
pub(super) fn codestream(size: (u32, u32), tile: (u32, u32), components: u16) -> Vec<u8> {
    let mut bytes = vec![0xff, 0x4f, 0xff, 0x51];
    bytes.extend((38 + 3 * components).to_be_bytes());
    bytes.extend([0, 0]);
    for side in [size.0, size.1, 0, 0, tile.0, tile.1, 0, 0] {
        bytes.extend(side.to_be_bytes());
    }
    bytes.extend(components.to_be_bytes());
    bytes.extend([7, 1, 1].repeat(usize::from(components)));
    bytes
}

/// A gray codestream of `size` in one tile.
pub(super) fn jpx(size: (u32, u32)) -> Vec<u8> {
    codestream(size, size, 1)
}

/// The page information segment of a JBIG2 page of `size`, with nothing on it.
pub(super) fn jbig2((width, height): (u32, u32)) -> Vec<u8> {
    // Number 0, type 48, no reference, page 1, 19 bytes of data.
    let mut bytes = vec![0, 0, 0, 0, 48, 0, 1, 0, 0, 0, 19];
    for side in [width, height, 0, 0] {
        bytes.extend(side.to_be_bytes());
    }
    bytes.extend([0, 0, 0]);
    bytes
}

/// A zlib stream holding `data` in one stored (uncompressed) block.
pub(super) fn zlib(data: &[u8]) -> Vec<u8> {
    let length = u16::try_from(data.len()).unwrap();
    let mut out = vec![0x78, 0x01, 0x01];
    out.extend(length.to_le_bytes());
    out.extend((!length).to_le_bytes());
    out.extend(data);
    let (mut low, mut high) = (1_u32, 0_u32);
    for byte in data {
        low = (low + u32::from(*byte)) % 65_521;
        high = (high + low) % 65_521;
    }
    out.extend((high << 16 | low).to_be_bytes());
    out
}

pub(super) fn ascii85(data: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = data.chunks(4).flat_map(ascii85_group).collect();
    out.extend(b"~>");
    out
}

/// Up to four bytes as one more digit than there are of them.
fn ascii85_group(chunk: &[u8]) -> Vec<u8> {
    let mut four = [0; 4];
    four[..chunk.len()].copy_from_slice(chunk);
    let value = u32::from_be_bytes(four);
    let digits = (0..5).rev().map(|at| value / 85_u32.pow(at) % 85);
    let digits = digits.map(|digit| b'!' + digit as u8);
    digits.take(chunk.len() + 1).collect()
}

/// A JBIG2 page of `width`, of unknown height, ending a stripe at row `last`.
pub(super) fn striped((width, last): (u32, u32)) -> Vec<u8> {
    let mut bytes = jbig2((width, u32::MAX));
    // Number 1, type 50, no reference, page 1, 4 bytes of data.
    bytes.extend([0, 0, 0, 1, 50, 0, 1, 0, 0, 0, 4]);
    bytes.extend(last.to_be_bytes());
    bytes
}
