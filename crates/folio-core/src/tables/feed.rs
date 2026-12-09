//! The bytes the CSV parser reads: a file region, as UTF-8 or as bytes that
//! keep ASCII as it is. It fails once a record grows past the limit, so an
//! unclosed quote cannot eat the memory.

use std::fs::File;
use std::io::{self, Read};

use super::TableEncoding;
use super::wide::Utf16Reader;

enum Source {
    Plain(File),
    Wide(Utf16Reader),
}

/// A reader over a file that refuses to go on when the record being read is
/// above `max_record_bytes`.
pub struct Feed {
    source: Source,
    start: u64,
    read: u64,
    record_start: u64,
    max_record_bytes: u64,
}

impl Feed {
    /// `file` must already be at byte `start`.
    pub fn new(file: File, start: u64, encoding: TableEncoding, max_record_bytes: u64) -> Self {
        let source = match encoding {
            TableEncoding::Utf16Le => Source::Wide(Utf16Reader::new(file, start, false)),
            TableEncoding::Utf16Be => Source::Wide(Utf16Reader::new(file, start, true)),
            TableEncoding::Utf8 | TableEncoding::Windows1252 => Source::Plain(file),
        };
        Self {
            source,
            start,
            read: 0,
            record_start: 0,
            max_record_bytes,
        }
    }

    /// Says that a record ended after `position` bytes of what was read.
    pub fn record_ended_at(&mut self, position: u64) {
        self.record_start = position;
        if let Source::Wide(wide) = &mut self.source {
            wide.forget_before(position);
        }
    }

    /// The byte of the file that `position` bytes of what was read lead to.
    pub fn file_offset(&self, position: u64) -> u64 {
        match &self.source {
            Source::Plain(_) => self.start + position,
            Source::Wide(wide) => wide.source_offset(position).unwrap_or(self.start),
        }
    }

    /// Whether `error` is the refusal to read a record above the limit.
    pub fn is_record_too_large(error: &io::Error) -> bool {
        error.kind() == io::ErrorKind::OutOfMemory
    }
}

impl Read for Feed {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.read - self.record_start > self.max_record_bytes {
            return Err(io::Error::new(
                io::ErrorKind::OutOfMemory,
                "record too large",
            ));
        }
        let count = match &mut self.source {
            Source::Plain(file) => file.read(buf)?,
            Source::Wide(wide) => wide.read(buf)?,
        };
        self.read += count as u64;
        Ok(count)
    }
}
