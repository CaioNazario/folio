//! The ZIP of the package: `mimetype` first and stored, the rest deflated,
//! all with the same fixed date so a book always gives the same bytes.

use std::io::{self, Seek, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

pub struct Package<W: Write + Seek> {
    zip: ZipWriter<W>,
}

impl<W: Write + Seek> Package<W> {
    /// Starts the package in `out` with its `mimetype`.
    pub fn new(out: W) -> io::Result<Self> {
        let mut package = Self {
            zip: ZipWriter::new(out),
        };
        let stored = options(CompressionMethod::Stored);
        package.entry("mimetype", stored, b"application/epub+zip")?;
        Ok(package)
    }

    /// Writes the file `name`, deflated.
    pub fn add(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        self.entry(name, options(CompressionMethod::Deflated), bytes)
    }

    pub fn finish(self) -> io::Result<()> {
        self.zip.finish()?;
        Ok(())
    }

    fn entry(&mut self, name: &str, options: SimpleFileOptions, bytes: &[u8]) -> io::Result<()> {
        self.zip.start_file(name, options)?;
        self.zip.write_all(bytes)
    }
}

fn options(method: CompressionMethod) -> SimpleFileOptions {
    SimpleFileOptions::default()
        .compression_method(method)
        .last_modified_time(DateTime::default())
}
