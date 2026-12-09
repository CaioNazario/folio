//! UTF-16 as the UTF-8 the CSV parser reads, remembering where in the file
//! each line break was, so records can be indexed by file byte.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, Read};

/// Reads a UTF-16 file from a byte, giving its text as UTF-8.
pub struct Utf16Reader {
    file: File,
    big_endian: bool,
    /// Half a code unit left from the last chunk.
    odd: Option<u8>,
    /// A high surrogate waiting for its pair.
    high: Option<u16>,
    /// The UTF-8 not yet handed out.
    out: VecDeque<u8>,
    /// Bytes of UTF-8 produced so far.
    produced: u64,
    /// The byte of the file after the last whole character.
    source: u64,
    /// `(produced, source)` after each line break, in order.
    breaks: Vec<(u64, u64)>,
}

impl Utf16Reader {
    /// `file` must already be at byte `start`.
    pub fn new(file: File, start: u64, big_endian: bool) -> Self {
        Self {
            file,
            big_endian,
            odd: None,
            high: None,
            out: VecDeque::new(),
            produced: 0,
            source: start,
            breaks: Vec::new(),
        }
    }

    /// The byte of the file at `decoded` bytes of output: after the line
    /// break that ended there, or the end of what was read.
    pub fn source_offset(&self, decoded: u64) -> Option<u64> {
        if decoded == self.produced {
            return Some(self.source);
        }
        let found = self.breaks.binary_search_by_key(&decoded, |&(d, _)| d);
        found.ok().map(|i| self.breaks[i].1)
    }

    /// Forgets the line breaks before `decoded`.
    pub fn forget_before(&mut self, decoded: u64) {
        self.breaks.retain(|&(d, _)| d >= decoded);
    }

    fn push(&mut self, character: char) {
        let mut utf8 = [0; 4];
        let bytes = character.encode_utf8(&mut utf8).as_bytes();
        self.out.extend(bytes);
        self.produced += bytes.len() as u64;
    }

    fn unit(&mut self, unit: u16) {
        let pending = self.high.take();
        match (pending, char::decode_utf16([unit]).next()) {
            (None, Some(Ok(character))) => self.finish(character, 2),
            (None, _) if (0xD800..0xDC00).contains(&unit) => self.high = Some(unit),
            (Some(high), _) if (0xDC00..0xE000).contains(&unit) => {
                let pair = char::decode_utf16([high, unit]).next();
                self.finish(pair.and_then(Result::ok).unwrap_or('\u{fffd}'), 4);
            }
            (Some(_), _) => {
                self.finish('\u{fffd}', 2);
                self.unit(unit);
            }
            (None, _) => self.finish('\u{fffd}', 2),
        }
    }

    fn finish(&mut self, character: char, bytes: u64) {
        self.source += bytes;
        self.push(character);
        if character == '\n' || character == '\r' {
            self.breaks.push((self.produced, self.source));
        }
    }

    /// Reads a chunk of the file; the bytes read, 0 at the end.
    fn fill(&mut self) -> io::Result<usize> {
        let mut raw = [0; CHUNK];
        let read = self.file.read(&mut raw)?;
        let mut bytes: Vec<u8> = self.odd.take().into_iter().collect();
        bytes.extend_from_slice(&raw[..read]);
        if bytes.len() % 2 == 1 {
            self.odd = bytes.pop();
        }
        let (pairs, _) = bytes.as_chunks::<2>();
        for &pair in pairs {
            let unit = if self.big_endian {
                u16::from_be_bytes(pair)
            } else {
                u16::from_le_bytes(pair)
            };
            self.unit(unit);
        }
        Ok(read)
    }
}

/// Bytes of the file read at a time.
const CHUNK: usize = 8192;

impl Read for Utf16Reader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        while self.out.is_empty() && self.fill()? > 0 {}
        let count = buf.len().min(self.out.len());
        for slot in buf.iter_mut().take(count) {
            *slot = self.out.pop_front().unwrap_or_default();
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader(units: &[u16], big_endian: bool) -> (tempfile::TempDir, Utf16Reader) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        let bytes: Vec<u8> = units
            .iter()
            .flat_map(|unit| {
                if big_endian {
                    unit.to_be_bytes()
                } else {
                    unit.to_le_bytes()
                }
            })
            .collect();
        std::fs::write(&path, bytes).unwrap();
        (
            dir,
            Utf16Reader::new(File::open(&path).unwrap(), 0, big_endian),
        )
    }

    fn all(reader: &mut Utf16Reader) -> String {
        let mut text = String::new();
        reader.read_to_string(&mut text).unwrap();
        text
    }

    #[test]
    fn utf16_le_is_read_as_utf8() {
        let units: Vec<u16> = "a,é\n".encode_utf16().collect();
        let (_dir, mut reader) = reader(&units, false);

        assert_eq!(all(&mut reader), "a,é\n");
    }

    #[test]
    fn utf16_be_with_surrogate_pair_is_read_as_utf8() {
        let units: Vec<u16> = "a😀b\n".encode_utf16().collect();
        let (_dir, mut reader) = reader(&units, true);

        assert_eq!(all(&mut reader), "a😀b\n");
    }

    #[test]
    fn offset_after_a_line_break_is_a_file_byte() {
        let units: Vec<u16> = "ab\ncd\n".encode_utf16().collect();
        let (_dir, mut reader) = reader(&units, false);
        all(&mut reader);

        // "ab\n" is 3 bytes of UTF-8 and 6 of the file.
        assert_eq!(reader.source_offset(3), Some(6));
    }
}
