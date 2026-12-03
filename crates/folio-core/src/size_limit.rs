//! The most the core reads of one file into memory (spec 07, "Arquivos
//! grandes"). The bytes of a PDF or DOCX are copied again in the webview, so
//! a file that only exists to exhaust the memory is refused up front.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::{Error, Result};

/// The largest file read whole: 128 MiB, the same on desktop and Android.
pub const MAX_DOCUMENT_BYTES: u64 = 128 * 1024 * 1024;

/// The bytes of `file`, open at `path`, refusing it above `limit` with
/// [`Error::TooLarge`]. The size on disk is checked before reading.
pub(crate) fn read_capped(file: File, path: &Path, limit: u64) -> Result<Vec<u8>> {
    let size = file.metadata().map_err(|e| Error::io(path, e))?.len();
    if size > limit {
        return Err(Error::TooLarge { limit });
    }
    read_within(file, path, limit)
}

/// All of `source`, refusing it past `limit` bytes: the first byte beyond
/// the limit stops the reading, so a file that grows meanwhile is capped too.
pub(crate) fn read_within(source: impl Read, path: &Path, limit: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    // One byte past the limit tells whether the source goes on.
    source
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| Error::io(path, e))?;
    if bytes.len() as u64 > limit {
        return Err(Error::TooLarge { limit });
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use std::fs::OpenOptions;
    use std::io::Cursor;

    use super::*;

    fn file_with(dir: &Path, content: &[u8]) -> (File, std::path::PathBuf) {
        let path = dir.join("doc.bin");
        std::fs::write(&path, content).unwrap();
        (File::open(&path).unwrap(), path)
    }

    #[test]
    fn read_capped_refuses_file_over_limit_without_reading() {
        let dir = tempfile::tempdir().unwrap();
        let (_, path) = file_with(dir.path(), b"12345678901");
        // A write-only handle fails if read: only the size check can answer.
        let unreadable = OpenOptions::new().write(true).open(&path).unwrap();

        let result = read_capped(unreadable, &path, 10);

        assert!(matches!(result, Err(Error::TooLarge { limit: 10 })));
    }

    #[test]
    fn read_capped_accepts_file_at_limit() {
        let dir = tempfile::tempdir().unwrap();
        let (file, path) = file_with(dir.path(), b"1234567890");

        assert_eq!(read_capped(file, &path, 10).unwrap(), b"1234567890");
    }

    #[test]
    fn read_within_refuses_source_that_runs_past_limit() {
        let source = Cursor::new(b"12345678901".to_vec());

        let result = read_within(source, Path::new("doc.bin"), 10);

        assert!(matches!(result, Err(Error::TooLarge { limit: 10 })));
    }
}
