//! Opening a PDF, with the reader errors for what can go wrong.

use hayro_interpret::hayro_syntax::{DecryptionError, LoadPdfError, Pdf, PdfData};

use super::super::ReadError;

const NEEDS_PASSWORD: LoadPdfError = LoadPdfError::Decryption(DecryptionError::PasswordProtected);

/// The PDF in `bytes`. The empty password comes first: it opens a PDF
/// with no user password (only an owner one), and then `password` is
/// ignored.
pub fn open(bytes: &[u8], password: Option<&str>) -> Result<Pdf, ReadError> {
    open_owned(bytes.to_vec(), password)
}

/// [`open`] for bytes the PDF may keep: they are not copied.
pub fn open_owned(bytes: Vec<u8>, password: Option<&str>) -> Result<Pdf, ReadError> {
    let data = PdfData::from(bytes);
    match (load(data.clone(), ""), password) {
        (Err(NEEDS_PASSWORD), Some(password)) => {
            load(data, password).map_err(|e| read_error(e, ReadError::WrongPassword))
        }
        (result, _) => result.map_err(|e| read_error(e, ReadError::PasswordRequired)),
    }
}

/// Whether the PDF in `bytes` needs a password to open: the empty one
/// does not open it.
pub fn needs_password(bytes: &[u8]) -> bool {
    matches!(load(bytes.to_vec(), ""), Err(NEEDS_PASSWORD))
}

fn load(data: impl Into<PdfData>, password: &str) -> Result<Pdf, LoadPdfError> {
    Pdf::new_with_password(data, password)
}

/// `error` as a reader error, `refused` when the password did not open
/// the PDF.
fn read_error(error: LoadPdfError, refused: ReadError) -> ReadError {
    match error {
        NEEDS_PASSWORD => refused,
        other => ReadError::Failed(format!("{other:?}")),
    }
}
