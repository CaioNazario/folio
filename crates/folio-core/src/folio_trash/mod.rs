//! The Folio trash (spec 11): deleted items live in `.folio/trash/<id>/`
//! inside the workspace, where the Folio lists, restores and purges them.

mod list;
mod orphans;
mod purge;
mod restore;
mod send;
#[cfg(test)]
pub(crate) mod test_support;

use crate::documents::Format;
pub use purge::TRASH_RETENTION_MS;
pub(crate) use send::Entry;

/// What a trashed item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum TrashKind {
    Document,
    Dir,
}

impl TrashKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Dir => "dir",
        }
    }

    pub(crate) fn from_db(text: &str) -> Self {
        if text == "dir" {
            Self::Dir
        } else {
            Self::Document
        }
    }
}

/// Where a trashed item came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum TrashOrigin {
    Workspace,
    Inbox,
}

impl TrashOrigin {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Inbox => "inbox",
        }
    }

    pub(crate) fn from_db(text: &str) -> Self {
        if text == "inbox" {
            Self::Inbox
        } else {
            Self::Workspace
        }
    }
}

/// An item of the Folio trash, as the interface lists it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrashItem {
    pub id: String,
    /// The item's name, as it was on disk (lossy when it is not UTF-8).
    pub name: String,
    pub kind: TrashKind,
    /// The format the name of a document says; `None` for a folder or an
    /// unknown name.
    pub format: Option<Format>,
    pub origin: TrashOrigin,
    /// Where it was, relative to the workspace; `None` for a file of the
    /// inbox.
    pub original_path: Option<String>,
    /// When it was deleted, in ms UTC.
    pub deleted_at: i64,
    /// When it is deleted for good, in ms UTC: the interface shows the days
    /// left without knowing the retention.
    pub purge_at: i64,
}
