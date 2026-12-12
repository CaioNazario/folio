//! What crosses the bridge about an EPUB (spec 14, "Commands").

use super::layout::Layout;
use super::toc::TocEntry;
use crate::recents::ReadingPosition;

/// An open book: its chapters, its table of contents and where the user
/// stopped.
#[derive(Debug, Clone, PartialEq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EpubBook {
    pub chapters: Vec<EpubChapterInfo>,
    pub toc: Vec<TocEntry>,
    pub position: Option<ReadingPosition>,
}

/// A chapter of an open book.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EpubChapterInfo {
    pub layout: Layout,
    /// The page of a fixed-layout chapter, in CSS pixels.
    pub width: Option<u32>,
    pub height: Option<u32>,
}

/// A chapter ready for the stage.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EpubChapter {
    /// The sanitized body of the chapter.
    pub html: String,
    /// The CSS of the book, resolved.
    pub css: String,
}
