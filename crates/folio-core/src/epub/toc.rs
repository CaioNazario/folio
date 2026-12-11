//! The table of contents of an EPUB (spec 14, "Sumário").

use std::cell::Cell;

use super::package::{Opf, resolve};
use crate::readers::{Element, Node, Package};

/// An entry of the table of contents.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct TocEntry {
    pub label: String,
    /// The chapter it leads to, from 1; none when it is not in the spine.
    pub chapter: Option<u32>,
    /// The fragment after `#`, if any.
    pub anchor: Option<String>,
    pub children: Vec<TocEntry>,
}

/// The table of contents of the book whose OPF is `opf`.
pub fn read_toc(package: &mut Package, opf: &Opf) -> Vec<TocEntry> {
    let nav = opf
        .nav
        .as_deref()
        .and_then(|path| nav_toc(package, opf, path));
    let ncx = || {
        opf.ncx
            .as_deref()
            .and_then(|path| ncx_toc(package, opf, path))
    };
    let toc = nav.or_else(ncx).filter(|toc| !toc.is_empty());
    toc.unwrap_or_else(|| chapter_titles(package, opf))
}

/// The chapters in order, by the `<title>` of each; an empty label when it
/// has none (the frontend shows "Capítulo N").
fn chapter_titles(package: &mut Package, opf: &Opf) -> Vec<TocEntry> {
    let entries = (1..).zip(&opf.chapters).map(|(number, chapter)| {
        let document = package.optional_xml(&chapter.path).ok().flatten();
        let title = document
            .as_ref()
            .and_then(|d| d.descendants("title").first().copied().map(label_of));
        TocEntry {
            label: title.unwrap_or_default(),
            chapter: Some(number),
            anchor: None,
            children: Vec::new(),
        }
    });
    entries.collect()
}

/// The `<nav epub:type="toc">` of the navigation document at `path`.
fn nav_toc(package: &mut Package, opf: &Opf, path: &str) -> Option<Vec<TocEntry>> {
    let document = package.optional_xml(path).ok()??;
    let navs = document.descendants("nav");
    let toc = navs
        .into_iter()
        .find(|nav| nav.attribute("type") == Some("toc"))?;
    Some(Links::new(opf, path).entries(toc.child("ol")?, 1))
}

/// The `navMap` of the NCX at `path`.
fn ncx_toc(package: &mut Package, opf: &Opf, path: &str) -> Option<Vec<TocEntry>> {
    let document = package.optional_xml(path).ok()??;
    let map = document.child("navMap")?;
    Some(Links::new(opf, path).entries(map, 1))
}

/// The text of `element` and of all it holds, its spaces joined: the
/// label of an entry, without its markup.
fn label_of(element: &Element) -> String {
    let mut words = Vec::new();
    collect_words(element, &mut words);
    words.join(" ")
}

fn collect_words(element: &Element, words: &mut Vec<String>) {
    for node in &element.children {
        match node {
            Node::Text(text) => words.extend(text.split_whitespace().map(str::to_string)),
            Node::Element(child) => collect_words(child, words),
        }
    }
}

/// The label, the link and the nested list of an entry: a nav `<li>`
/// (`<a>` or `<span>`, then `<ol>`) or an NCX `navPoint`.
fn parts_of(node: &Element) -> (Option<&Element>, Option<&str>, Option<&Element>) {
    if node.name == "li" {
        let link = node.child("a").or_else(|| node.child("span"));
        return (
            link,
            link.and_then(|a| a.attribute("href")),
            node.child("ol"),
        );
    }
    let content = node.child("content").and_then(|c| c.attribute("src"));
    (node.child("navLabel"), content, Some(node))
}

/// An entry stays when it leads to a chapter or holds entries that do.
fn leads_somewhere(entry: &TocEntry) -> bool {
    entry.chapter.is_some() || !entry.children.is_empty()
}

/// Where the links of a table of contents lead, from the file at `base`.
struct Links<'a> {
    opf: &'a Opf,
    base: &'a str,
    /// Entries read so far, against `MAX_ENTRIES`.
    read: Cell<usize>,
}

/// The most entries and levels a table of contents keeps (spec 14).
const MAX_ENTRIES: usize = 10_000;
const MAX_DEPTH: usize = 16;

impl<'a> Links<'a> {
    fn new(opf: &'a Opf, base: &'a str) -> Self {
        let read = Cell::new(0);
        Self { opf, base, read }
    }

    /// The entries under `parent` (the `<li>` of a nav `<ol>`, the
    /// `navPoint` of an NCX), at level `depth` from 1.
    fn entries(&self, parent: &Element, depth: usize) -> Vec<TocEntry> {
        if depth > MAX_DEPTH {
            return Vec::new();
        }
        let nodes = parent
            .elements()
            .filter(|e| e.name == "li" || e.name == "navPoint");
        let entries = nodes.map_while(|node| self.take().then(|| self.entry(node, depth)));
        entries.filter(leads_somewhere).collect()
    }

    /// Counts one more entry; false once the limit is reached.
    fn take(&self) -> bool {
        let read = self.read.get();
        self.read.set(read + 1);
        read < MAX_ENTRIES
    }

    fn entry(&self, node: &Element, depth: usize) -> TocEntry {
        let (label, href, nested) = parts_of(node);
        let (chapter, anchor) = href.map_or((None, None), |href| self.target(href));
        TocEntry {
            label: label.map(label_of).unwrap_or_default(),
            chapter,
            anchor,
            children: nested
                .map(|n| self.entries(n, depth + 1))
                .unwrap_or_default(),
        }
    }

    /// The chapter, from 1, and the anchor `href` leads to.
    fn target(&self, href: &str) -> (Option<u32>, Option<String>) {
        let (file, anchor) = href.split_once('#').unwrap_or((href, ""));
        let anchor = (!anchor.is_empty()).then(|| anchor.to_string());
        let path = resolve(self.base, file);
        let index = self
            .opf
            .chapters
            .iter()
            .position(|c| Some(&c.path) == path.as_ref());
        (index.map(|i| i as u32 + 1), anchor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epub::package::{opf_path, read_opf};
    use crate::epub::test_books::{Book, epub, xhtml};

    /// The table of contents of `bytes`.
    fn toc_of(bytes: &[u8]) -> Vec<TocEntry> {
        let mut package = Package::open(bytes).unwrap();
        let path = opf_path(&mut package).unwrap();
        let opf = read_opf(&mut package, &path).unwrap();
        read_toc(&mut package, &opf)
    }

    fn entry(label: &str, chapter: u32, anchor: Option<&str>, children: Vec<TocEntry>) -> TocEntry {
        TocEntry {
            label: label.to_string(),
            chapter: Some(chapter),
            anchor: anchor.map(str::to_string),
            children,
        }
    }

    fn two_chapters() -> Vec<crate::epub::test_books::Chapter<'static>> {
        vec![
            xhtml("Text/um.xhtml", "Um", "<p>a</p>"),
            xhtml("Text/dois.xhtml", "Dois", "<p>b</p>"),
        ]
    }

    #[test]
    fn nav_toc_gives_nested_entries_with_anchors() {
        let nav = r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol>
            <li><a href="Text/um.xhtml">Um</a></li>
            <li><a href="Text/dois.xhtml#s2">Dois</a><ol><li><a href="Text/dois.xhtml#s3"> Dois  e
              meio </a></li></ol></li>
            </ol></nav></body></html>"#;
        let book = Book {
            chapters: two_chapters(),
            items: r#"<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>"#,
            files: vec![("OEBPS/nav.xhtml", nav.as_bytes().to_vec())],
            ..Book::default()
        };

        let toc = toc_of(&epub(&book));

        let inner = entry("Dois e meio", 2, Some("s3"), vec![]);
        assert_eq!(
            toc,
            [
                entry("Um", 1, None, vec![]),
                entry("Dois", 2, Some("s2"), vec![inner])
            ]
        );
    }

    const NCX: &str = r#"<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/"><navMap>
            <navPoint id="n1"><navLabel><text>Um</text></navLabel><content src="Text/um.xhtml"/></navPoint>
            <navPoint id="n2"><navLabel><text>Dois</text></navLabel><content src="Text/dois.xhtml#s2"/>
              <navPoint id="n3"><navLabel><text>Dois e meio</text></navLabel><content src="Text/dois.xhtml#s3"/></navPoint>
            </navPoint></navMap></ncx>"#;

    #[test]
    fn ncx_gives_nested_entries_when_there_is_no_nav() {
        let book = Book {
            chapters: two_chapters(),
            items: r#"<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#,
            spine: r#"toc="ncx""#,
            files: vec![("OEBPS/toc.ncx", NCX.as_bytes().to_vec())],
            version: "2.0",
            ..Book::default()
        };

        let toc = toc_of(&epub(&book));

        let inner = entry("Dois e meio", 2, Some("s3"), vec![]);
        assert_eq!(
            toc,
            [
                entry("Um", 1, None, vec![]),
                entry("Dois", 2, Some("s2"), vec![inner])
            ]
        );
    }

    #[test]
    fn book_without_toc_lists_chapters_by_title() {
        let chapters = vec![
            xhtml("um.xhtml", "Um", "<p>a</p>"),
            xhtml("dois.xhtml", " ", "<p>b</p>"),
        ];

        let toc = toc_of(&epub(&Book {
            chapters,
            ..Book::default()
        }));

        assert_eq!(
            toc,
            [entry("Um", 1, None, vec![]), entry("", 2, None, vec![])]
        );
    }

    #[test]
    fn toc_entry_outside_the_spine_keeps_only_its_children() {
        let nav = r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol>
            <li><a href="Text/creditos.xhtml">Créditos</a></li>
            <li><span>Parte I</span><ol><li><a href="Text/um.xhtml">Um</a></li></ol></li>
            </ol></nav></body></html>"#;
        let book = Book {
            chapters: two_chapters(),
            items: r#"<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>"#,
            files: vec![("OEBPS/nav.xhtml", nav.as_bytes().to_vec())],
            ..Book::default()
        };

        let toc = toc_of(&epub(&book));

        let part = TocEntry {
            label: "Parte I".into(),
            chapter: None,
            anchor: None,
            children: vec![entry("Um", 1, None, vec![])],
        };
        assert_eq!(toc, [part]);
    }

    /// The book of `two_chapters` whose navigation `<ol>` is `list`.
    fn book_with_nav(list: &str) -> Vec<u8> {
        let nav = format!(
            r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc">{list}</nav></body></html>"#
        );
        epub(&Book {
            chapters: two_chapters(),
            items: r#"<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>"#,
            files: vec![("OEBPS/nav.xhtml", nav.into_bytes())],
            ..Book::default()
        })
    }

    fn depth(entries: &[TocEntry]) -> usize {
        entries
            .iter()
            .map(|e| 1 + depth(&e.children))
            .max()
            .unwrap_or(0)
    }

    fn count(entries: &[TocEntry]) -> usize {
        entries.iter().map(|e| 1 + count(&e.children)).sum()
    }

    #[test]
    fn toc_over_its_limits_is_cut() {
        let link = r#"<a href="Text/um.xhtml">Um</a>"#;
        let nested = (0..20).fold(String::new(), |inner, _| {
            format!("<ol><li>{link}{inner}</li></ol>")
        });
        let wide = format!("<ol>{}</ol>", format!("<li>{link}</li>").repeat(10_050));

        let deep = toc_of(&book_with_nav(&nested));
        let long = toc_of(&book_with_nav(&wide));

        assert_eq!(depth(&deep), 16);
        assert_eq!(count(&long), 10_000);
    }
}
