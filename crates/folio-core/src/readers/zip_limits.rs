//! The size limit of a ZIP package once inflated, shared by the packaged
//! formats (DOCX, spec 07; XLSX, ODS and EPUB, specs 12 and 14).

use std::io::{Cursor, Read};

use zip::ZipArchive;

use super::ReadError;

/// Fails when the parts of the ZIP `bytes` inflate past `limit` bytes
/// together. Each part is inflated into a sink: nothing is kept.
pub fn check_inflated(bytes: &[u8], limit: u64) -> Result<(), ReadError> {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(failed)?;
    let mut left = limit;
    for index in 0..zip.len() {
        let part = zip.by_index(index).map_err(failed)?;
        // One byte past what is left tells the part goes beyond the limit.
        let inflated = std::io::copy(&mut part.take(left.saturating_add(1)), &mut std::io::sink())
            .map_err(failed)?;
        left = left.checked_sub(inflated).ok_or_else(too_large)?;
    }
    Ok(())
}

fn too_large() -> ReadError {
    ReadError::Failed("package inflates past the size limit".into())
}

fn failed(error: impl std::fmt::Display) -> ReadError {
    ReadError::Failed(error.to_string())
}
