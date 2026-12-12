//! The commands on an EPUB (spec 14, "Commands").

use std::sync::Arc;

use uuid::Uuid;

use super::chapter::{chapter_html, parse_chapter};
use super::files::BookFiles;
use super::links::Links;
use super::package::{SpineChapter, opf_path, read_opf};
use super::session::EpubSession;
use super::styles::book_css;
use super::toc::read_toc;
use super::types::{EpubBook, EpubChapter, EpubChapterInfo};
use crate::documents::Format;
use crate::documents::file_facts::FileFacts;
use crate::readers::{Package, ReadError, check_inflated};
use crate::recents::ReadingPosition;
use crate::size_limit::read_capped;
use crate::workspace::Workspace;
use crate::{Error, Result};

impl Workspace {
    /// Opens the book `id`: its chapters, its table of contents and the
    /// saved position. The package stays in memory while the book is open.
    pub fn open_epub(&self, id: Uuid) -> Result<EpubBook> {
        let session = self.start_epub(id)?;
        let mut package = Package::open(&session.bytes).map_err(|e| read_failed(id, e))?;
        Ok(EpubBook {
            chapters: session.opf.chapters.iter().map(chapter_info).collect(),
            toc: read_toc(&mut package, &session.opf),
            position: self
                .position(id)?
                .map(|p| within(p, session.opf.chapters.len())),
        })
    }

    /// The chapter `chapter` (from 1) of the book `id`, ready for the stage.
    pub fn epub_chapter(&self, id: Uuid, chapter: u32) -> Result<EpubChapter> {
        let session = self.epub_session(id)?;
        let spine = chapter
            .checked_sub(1)
            .and_then(|i| session.opf.chapters.get(i as usize));
        let spine = spine.ok_or(Error::InvalidPosition)?;
        read_chapter(&session, id, &spine.path).map_err(|e| read_failed(id, e))
    }

    /// The open book `id`, opened now if it is not; a book whose file
    /// changed is let go.
    fn epub_session(&self, id: Uuid) -> Result<Arc<EpubSession>> {
        let Some(session) = self.epubs.get(id) else {
            return self.start_epub(id);
        };
        if session.facts.still_match(&session.path)? {
            return Ok(session);
        }
        self.epubs.remove(id);
        Err(Error::DocumentChanged(id))
    }

    /// Closes the book `id`: its package is let go.
    pub fn close_epub(&self, id: Uuid) {
        self.epubs.remove(id);
    }

    fn start_epub(&self, id: Uuid) -> Result<Arc<EpubSession>> {
        let (doc, file, path) = self.open_valid(id)?;
        if doc.format != Format::Epub {
            return Err(Error::InvalidDocument(id.into()));
        }
        // An EPUB has no password: protected means locked by DRM (spec 04).
        if doc.protected {
            return Err(Error::DrmProtected(id));
        }
        let limit = self.epubs.max_bytes();
        let bytes = read_capped(file, &path, limit)?;
        check_inflated(&bytes, limit).map_err(|e| read_failed(id, e))?;
        let opf = opf_of(&bytes).map_err(|e| read_failed(id, e))?;
        let facts = FileFacts::read(&path)?;
        let session = EpubSession {
            bytes,
            opf,
            path,
            facts,
        };
        Ok(self.epubs.insert(id, session))
    }
}

fn opf_of(bytes: &[u8]) -> std::result::Result<super::package::Opf, ReadError> {
    let mut package = Package::open(bytes)?;
    let path = opf_path(&mut package)?;
    read_opf(&mut package, &path)
}

fn read_chapter(
    session: &EpubSession,
    id: Uuid,
    path: &str,
) -> std::result::Result<EpubChapter, ReadError> {
    let mut package = Package::open(&session.bytes)?;
    let xhtml = package.bytes(path)?;
    let xhtml = xhtml.ok_or_else(|| ReadError::Failed(format!("missing chapter {path}")))?;
    let document = parse_chapter(&String::from_utf8_lossy(&xhtml))?;
    let links = Links {
        opf: &session.opf,
        chapter: path,
    };
    let mut files = BookFiles::new(&mut package, &session.opf.fonts);
    let html = chapter_html(&document, &links, &mut |url| files.image(path, url));
    // The tail of a v7 id is the random part: books differ in it.
    let prefix = format!("folio-book-{}", &id.simple().to_string()[24..]);
    let css = book_css(&document, path, &mut files, &prefix);
    Ok(EpubChapter { html, css })
}

/// `position` on one of `chapters` chapters: a chapter gone (the book
/// changed) falls on the last one, at the same fraction.
fn within(position: ReadingPosition, chapters: usize) -> ReadingPosition {
    let last = u32::try_from(chapters).unwrap_or(u32::MAX);
    match position {
        ReadingPosition::Chapter { chapter, fraction } => ReadingPosition::Chapter {
            chapter: chapter.min(last),
            fraction,
        },
        other => other,
    }
}

fn chapter_info(chapter: &SpineChapter) -> EpubChapterInfo {
    EpubChapterInfo {
        layout: chapter.layout,
        width: chapter.page.map(|(width, _)| width),
        height: chapter.page.map(|(_, height)| height),
    }
}

fn read_failed(id: Uuid, error: ReadError) -> Error {
    Error::read_document(id.into(), error)
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
