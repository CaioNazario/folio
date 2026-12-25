//! PDF to EPUB (spec 08, "PDF → EPUB").

mod book;
#[cfg(test)]
mod cover_tests;
mod language;
mod outline;
mod pages;
#[cfg(test)]
mod tests;

use std::io;
use std::path::{Path, PathBuf};

use sha1::{Digest, Sha1};
use uuid::Uuid;

use super::read::read_book;
use super::{Control, Stage, derivative_name};
use crate::documents::{Document, Format};
use crate::integrity::publish_new_file;
use crate::workspace::Workspace;
use crate::writers::write_covered_epub;
use crate::{Error, Result};

impl Workspace {
    /// Publishes the book of the PDF `original` next to it, written straight
    /// into the temp file.
    pub(super) fn publish_pdf_epub(
        &self,
        original: &Document,
        bytes: Vec<u8>,
        password: Option<&str>,
        control: &Control,
    ) -> Result<PathBuf> {
        let identifier = identifier_of(&bytes);
        let read = read_book(&bytes, password, control).map_err(|e| Error::read(original.id, e))?;
        control.report(Stage::Writing, None);
        let facts = self.facts_of(original, identifier);
        let (book, contents) = book::book_of_pdf(read.model, &read.outline, facts);
        let book = book::declaring(book, read.language);
        let pages = pages::page_starts(&book.chapters, read.labels);
        let full = original.path.resolve(self.root());
        let dir = full.parent().unwrap_or(self.root());
        let name = derivative_name(original, Format::Epub);
        let published = publish_new_file(self.tmp_dir(), dir, &name, |file| {
            write_covered_epub(book, contents, pages, read.cover, file)?;
            // The last check: failing here discards the temp file.
            unless_cancelled(control)
        });
        published.map_err(|error| match control.is_cancelled() {
            true => Error::ConversionCancelled(original.id),
            false => error,
        })
    }

    /// What the book takes from outside the PDF.
    fn facts_of(&self, original: &Document, identifier: Uuid) -> book::Facts {
        let stem = Path::new(original.path.file_name()).file_stem();
        book::Facts {
            identifier,
            file_stem: stem.unwrap_or_default().to_string_lossy().into_owned(),
            modified_at: self.clock.now_millis(),
        }
    }
}

fn unless_cancelled(control: &Control) -> io::Result<()> {
    if control.is_cancelled() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    Ok(())
}

/// A UUID from the SHA-1 of the PDF: the same file makes the same book.
fn identifier_of(bytes: &[u8]) -> Uuid {
    let hash = Sha1::digest(bytes);
    let mut half = [0; 16];
    half.copy_from_slice(&hash[..16]);
    uuid::Builder::from_sha1_bytes(half).into_uuid()
}
