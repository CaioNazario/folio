//! The filters in front of an image codec, undone far enough to read the size
//! the codec will find, never past a ceiling.

use std::borrow::Cow;
use std::io::Read;

use flate2::read::ZlibDecoder;

/// The most a filter is undone to. The size of an image is at the start of its
/// data, and the pages of a scan weigh far less than this.
const MAX_OUTPUT: u64 = 16 << 20;

/// `data` with `filters` undone, in their order; `None` when one of them is
/// not Flate or ASCII85, or its data is not what it says.
pub(super) fn unfiltered<'a>(data: &'a [u8], filters: &[Vec<u8>]) -> Option<Cow<'a, [u8]>> {
    filters
        .iter()
        .try_fold(Cow::Borrowed(data), |data, filter| {
            let undone = match filter.as_slice() {
                b"FlateDecode" | b"Fl" => inflate(&data),
                b"ASCII85Decode" | b"A85" => ascii85(&data),
                _ => None,
            };
            undone.map(Cow::Owned)
        })
}

/// The zlib stream `data` inflated. A broken or cut end keeps what came
/// before it.
fn inflate(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    // What a failed read leaves in `out` is what counts.
    let _ = ZlibDecoder::new(data)
        .take(MAX_OUTPUT)
        .read_to_end(&mut out);
    Some(out)
}

/// The bytes of the ASCII85 `data`, up to its `~>`.
fn ascii85(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut group = Group::default();
    let data = data.iter().take_while(|byte| **byte != b'~');
    for byte in data.filter(|byte| !byte.is_ascii_whitespace()) {
        if out.len() as u64 >= MAX_OUTPUT {
            return Some(out);
        }
        group.push(*byte, &mut out)?;
    }
    out.extend(group.rest());
    Some(out)
}

/// The five digits of base 85 that make four bytes.
#[derive(Default)]
struct Group {
    value: u64,
    digits: u32,
}

impl Group {
    /// Takes `byte`, writing to `out` what it completes; `None` when it is no
    /// digit.
    fn push(&mut self, byte: u8, out: &mut Vec<u8>) -> Option<()> {
        if byte == b'z' && self.digits == 0 {
            out.extend([0; 4]);
            return Some(());
        }
        let digit = byte.checked_sub(b'!').filter(|digit| *digit < 85)?;
        self.value = self.value * 85 + u64::from(digit);
        self.digits += 1;
        if self.digits == 5 {
            out.extend(u32::try_from(self.value).ok()?.to_be_bytes());
            *self = Self::default();
        }
        Some(())
    }

    /// The bytes of a final group, one fewer than its digits.
    fn rest(self) -> Vec<u8> {
        if self.digits < 2 {
            return Vec::new();
        }
        // Padded with the highest digit.
        let value = (self.digits..5).fold(self.value, |value, _| value * 85 + 84);
        let bytes = (value as u32).to_be_bytes();
        bytes[..self.digits as usize - 1].to_vec()
    }
}
