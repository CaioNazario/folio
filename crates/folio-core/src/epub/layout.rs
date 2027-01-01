//! The layout of the chapters of an EPUB (spec 14, "Tipo de layout"):
//! reflowable or fixed, and the size of a fixed page.

use std::collections::HashMap;

use super::package::{SpineChapter, optional_package_head};
use crate::readers::{Element, Package};

/// How a chapter is laid out (spec 14, "Tipo de layout").
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub enum Layout {
    /// The text flows to fit the screen.
    Reflowable,
    /// Each page has a fixed size.
    Fixed,
}

/// Gives each fixed-layout chapter of `chapters` the page size `read` finds at
/// its path, read once per path; one without a size it can be fitted by flows.
pub fn set_page_sizes(
    chapters: &mut [SpineChapter],
    mut read: impl FnMut(&str) -> Option<(u32, u32)>,
) {
    let mut sizes = HashMap::new();
    for chapter in chapters.iter_mut().filter(|c| c.layout == Layout::Fixed) {
        let size = sizes.entry(chapter.path.clone());
        chapter.page = *size.or_insert_with(|| read(&chapter.path));
        if chapter.page.is_none() {
            chapter.layout = Layout::Reflowable;
        }
    }
}

/// The page size of the fixed-layout chapter at `path`: the `width` and
/// `height` of its viewport `<meta>`, or of the `viewBox` (else `width` and
/// `height`) of an SVG chapter. Read up to the node limit of the package.
pub fn page_size(package: &mut Package, path: &str) -> Option<(u32, u32)> {
    let chapter = optional_package_head(package, path).ok()??;
    if chapter.name == "svg" {
        return svg_size(&chapter);
    }
    let metas = chapter.descendants("meta");
    let viewport = metas
        .iter()
        .find(|m| m.attribute("name") == Some("viewport"))?;
    let content = viewport.attribute("content")?;
    let value = |key: &str| {
        let pairs = content
            .split([',', ';'])
            .filter_map(|pair| pair.split_once('='));
        let mut found = pairs
            .filter(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim());
        found.next()?.parse::<u32>().ok()
    };
    Some((value("width")?, value("height")?))
}

fn svg_size(svg: &Element) -> Option<(u32, u32)> {
    let number = |text: &str| text.trim().trim_end_matches("px").parse::<f64>().ok();
    let from_box = svg.attribute("viewBox").and_then(|view| {
        let values: Vec<f64> = view.split([' ', ',']).filter_map(number).collect();
        Some((*values.get(2)?, *values.get(3)?))
    });
    let from_size = || {
        Some((
            number(svg.attribute("width")?)?,
            number(svg.attribute("height")?)?,
        ))
    };
    let (width, height) = from_box.or_else(from_size)?;
    Some((width.round() as u32, height.round() as u32))
}

/// The layout an `itemref` sets for its chapter, if it sets one.
pub fn itemref_layout(itemref: &Element) -> Option<Layout> {
    let properties = itemref.attribute("properties")?.split_whitespace();
    properties.rev().find_map(|property| match property {
        "rendition:layout-pre-paginated" => Some(Layout::Fixed),
        "rendition:layout-reflowable" => Some(Layout::Reflowable),
        _ => None,
    })
}

/// The layout of the whole book: the `rendition:layout` of the OPF
/// metadata; without it (EPUB 2 included), reflowable.
pub fn book_layout(opf: &Element) -> Layout {
    let metas = opf.descendants("meta");
    let rendition = metas
        .iter()
        .find(|m| m.attribute("property") == Some("rendition:layout"));
    match rendition.map(|m| m.text()) {
        Some(value) if value.trim() == "pre-paginated" => Layout::Fixed,
        _ => Layout::Reflowable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epub::package::Opf;
    use crate::epub::package::tests::opf_of;
    use crate::epub::test_books::{Book, Chapter, epub, fixed_page, xhtml};

    fn layouts_of(opf: &Opf) -> Vec<Layout> {
        opf.chapters.iter().map(|c| c.layout).collect()
    }

    #[test]
    fn pre_paginated_book_is_fixed_layout() {
        let metadata = r#"<meta property="rendition:layout">pre-paginated</meta>"#;
        let chapters = vec![
            fixed_page("p1.xhtml", 600, 800),
            fixed_page("p2.xhtml", 600, 800),
        ];

        let opf = opf_of(&epub(&Book {
            chapters,
            metadata,
            ..Book::default()
        }))
        .unwrap();

        assert_eq!(layouts_of(&opf), [Layout::Fixed, Layout::Fixed]);
    }

    #[test]
    fn itemref_property_switches_the_layout_of_one_chapter() {
        let cover = Chapter {
            itemref: r#"properties="rendition:layout-pre-paginated""#,
            ..fixed_page("capa.xhtml", 600, 800)
        };
        let chapters = vec![cover, xhtml("cap1.xhtml", "Um", "<p>texto</p>")];

        let opf = opf_of(&epub(&Book {
            chapters,
            ..Book::default()
        }))
        .unwrap();

        assert_eq!(layouts_of(&opf), [Layout::Fixed, Layout::Reflowable]);
    }

    #[test]
    fn epub2_book_is_reflowable() {
        let chapters = vec![xhtml("cap1.xhtml", "Um", "<p>a</p>")];
        let book = Book {
            chapters,
            version: "2.0",
            ..Book::default()
        };

        assert_eq!(
            layouts_of(&opf_of(&epub(&book)).unwrap()),
            [Layout::Reflowable]
        );
    }

    #[test]
    fn fixed_layout_page_size_comes_from_the_viewport() {
        let metadata = r#"<meta property="rendition:layout">pre-paginated</meta>"#;
        let chapters = vec![fixed_page("p1.xhtml", 600, 800)];

        let opf = opf_of(&epub(&Book {
            chapters,
            metadata,
            ..Book::default()
        }))
        .unwrap();

        assert_eq!(opf.chapters[0].page, Some((600, 800)));
    }

    #[test]
    fn svg_chapter_page_size_comes_from_its_viewbox() {
        let metadata = r#"<meta property="rendition:layout">pre-paginated</meta>"#;
        let svg = Chapter {
            media_type: "image/svg+xml",
            content: r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 1600"><rect width="10" height="10"/></svg>"#.into(),
            ..xhtml("capa.svg", "", "")
        };

        let opf = opf_of(&epub(&Book {
            chapters: vec![svg],
            metadata,
            ..Book::default()
        }))
        .unwrap();

        assert_eq!(opf.chapters[0].page, Some((1200, 1600)));
    }

    #[test]
    fn fixed_layout_chapter_without_size_is_reflowable() {
        let metadata = r#"<meta property="rendition:layout">pre-paginated</meta>"#;
        let chapters = vec![xhtml("p1.xhtml", "Sem viewport", "<p>a</p>")];

        let opf = opf_of(&epub(&Book {
            chapters,
            metadata,
            ..Book::default()
        }))
        .unwrap();

        assert_eq!(
            (opf.chapters[0].layout, opf.chapters[0].page),
            (Layout::Reflowable, None)
        );
    }

    #[test]
    fn a_page_listed_many_times_is_read_once() {
        let page = SpineChapter {
            path: "OEBPS/p.xhtml".into(),
            layout: Layout::Fixed,
            page: None,
        };
        let mut chapters = vec![page; 3];
        let mut reads = 0;

        set_page_sizes(&mut chapters, |_| {
            reads += 1;
            Some((600, 800))
        });

        assert_eq!(reads, 1);
        let sizes: Vec<_> = chapters.iter().map(|c| c.page).collect();
        assert_eq!(sizes, [Some((600, 800)); 3]);
    }
}
