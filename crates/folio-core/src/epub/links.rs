//! The links of a chapter (spec 14, "Links").

use super::package::Opf;
use crate::paths::href_scheme;

/// The links of the chapter at `chapter` in the book of `opf`.
pub struct Links<'a> {
    pub opf: &'a Opf,
    pub chapter: &'a str,
}

impl Links<'_> {
    /// What `href` is written as, or `None` when it goes: a chapter of the
    /// book becomes `folio-epub:<chapter>#<anchor>`; an anchor in this chapter
    /// and a web or mail address stay (spec 07 asks before opening them).
    pub fn href(&self, href: &str) -> Option<String> {
        if href.starts_with('#') || is_external(href) {
            return Some(href.to_string());
        }
        let (chapter, anchor) = self.opf.target(self.chapter, href);
        let chapter = chapter?;
        Some(match anchor {
            Some(anchor) => format!("{SCHEME}:{chapter}#{anchor}"),
            None => format!("{SCHEME}:{chapter}"),
        })
    }
}

/// The scheme of a link to a chapter; only the EPUB sanitizer keeps it.
pub const SCHEME: &str = "folio-epub";

fn is_external(href: &str) -> bool {
    href_scheme(href).is_some_and(|scheme| matches!(scheme.as_str(), "http" | "https" | "mailto"))
}
