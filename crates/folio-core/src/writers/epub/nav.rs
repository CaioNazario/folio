//! The navigation document: the table of contents, one entry per chapter.

use super::text::xml;

/// An entry of the table of contents.
pub struct Entry {
    pub href: String,
    pub label: String,
}

/// The XHTML of `nav.xhtml`, titled after the book.
pub fn document(title: &str, entries: &[Entry]) -> String {
    let items: String = entries.iter().map(item).collect();
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">"#,
            r#"<head><title>{}</title></head><body><nav epub:type="toc"><ol>{}</ol></nav></body></html>"#,
        ),
        xml(title),
        items
    )
}

fn item(entry: &Entry) -> String {
    format!(
        r#"<li><a href="{}">{}</a></li>"#,
        entry.href,
        xml(&entry.label)
    )
}
