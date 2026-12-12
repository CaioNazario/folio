//! A chapter of an EPUB made ready for the stage (spec 14, "Capítulos: do
//! XHTML ao palco"): read as XML, written back as HTML and sanitized.

use std::borrow::Cow;

use super::css::{Reference, rewrite_css};
use super::entities::html_entity;
use super::files;
use super::links::{Links, SCHEME as LINK_SCHEME};
use super::svg::svg_document;
use crate::display::{ImageOutcome, MARKER_SCHEME, MarkedImage, marker, replace_markers};
use crate::readers::{Element, Node, ReadError, parse_with_entities};

/// The chapter `xhtml` as an XML tree.
pub fn parse_chapter(xhtml: &str) -> Result<Element, ReadError> {
    parse_with_entities(xhtml, html_entity)
}

/// The body of the chapter `document`, as sanitized HTML; `links` says what
/// each link becomes, and `images` each image address.
pub fn chapter_html(
    document: &Element,
    links: &Links,
    images: &mut dyn FnMut(&str) -> ImageOutcome,
) -> String {
    let mut writer = Writer::new(links, images);
    if let Some(body) = document.child("body") {
        writer.children(body);
    }
    let html = sanitize(&writer.html);
    replace_markers(html, &writer.images, &writer.outcomes)
}

/// The elements HTML writes without an end tag.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// Writes a chapter as HTML: every element but the void ones gets an end
/// tag, so `<div/>` stays empty instead of swallowing what follows. Image
/// addresses become markers, swapped after sanitizing (spec 07).
struct Writer<'r> {
    html: String,
    images: Vec<MarkedImage>,
    /// What each of `images` becomes.
    outcomes: Vec<ImageOutcome>,
    links: &'r Links<'r>,
    resolve: &'r mut dyn FnMut(&str) -> ImageOutcome,
}

impl<'r> Writer<'r> {
    fn new(links: &'r Links<'r>, resolve: &'r mut dyn FnMut(&str) -> ImageOutcome) -> Self {
        Self {
            html: String::new(),
            images: Vec::new(),
            outcomes: Vec::new(),
            links,
            resolve,
        }
    }

    fn children(&mut self, element: &Element) {
        element.children.iter().for_each(|child| self.node(child));
    }

    fn node(&mut self, node: &Node) {
        match node {
            Node::Text(text) => self.html.push_str(&escape(text)),
            Node::Element(element) => self.element(element),
        }
    }

    fn element(&mut self, element: &Element) {
        if element.name == "svg" {
            return self.svg(element);
        }
        self.html.push('<');
        self.html.push_str(&element.name);
        self.attributes(element);
        self.html.push('>');
        if VOID.contains(&element.name.as_str()) {
            return;
        }
        self.children(element);
        self.html.push_str(&format!("</{}>", element.name));
    }

    fn attributes(&mut self, element: &Element) {
        for (key, value) in &element.attributes {
            if let Some(value) = self.attribute(element, key, value) {
                self.html
                    .push_str(&format!(r#" {key}="{}""#, escape(&value)));
            }
        }
    }

    /// The value written for the attribute `key` of `element`, if it stays.
    fn attribute<'v>(
        &mut self,
        element: &Element,
        key: &str,
        value: &'v str,
    ) -> Option<Cow<'v, str>> {
        match (element.name.as_str(), key) {
            ("img", "src") => Some(Cow::Owned(self.image(element, value))),
            ("a", "href") => self.links.href(value).map(Cow::Owned),
            (_, "style") => Some(Cow::Owned(self.style(value))),
            _ => Some(Cow::Borrowed(value)),
        }
    }

    /// A `style` attribute, its `url(…)`s resolved as images.
    fn style(&mut self, css: &str) -> String {
        rewrite_css(css, &mut |reference| match reference {
            Reference::Url(url) => data_url((self.resolve)(&url)),
            Reference::Import(_) => None,
        })
    }

    /// The marker of the image at `src`.
    fn image(&mut self, element: &Element, src: &str) -> String {
        let outcome = (self.resolve)(src);
        let alt = element.attribute("alt").unwrap_or_default();
        self.mark(src, alt, outcome)
    }

    /// An inline `<svg>` becomes an image of its own (spec 14, "Imagens").
    fn svg(&mut self, element: &Element) {
        let resolve = &mut *self.resolve;
        let svg = svg_document(element, &mut |url| data_url(resolve(url)));
        let outcome = ImageOutcome::Embedded {
            mime: "image/svg+xml",
            bytes: svg.into_bytes(),
        };
        let marker = self.mark("", "", outcome);
        self.html.push_str(&format!(r#"<img src="{marker}">"#));
    }

    /// Records an image and gives its marker.
    fn mark(&mut self, url: &str, alt: &str, outcome: ImageOutcome) -> String {
        self.images.push(MarkedImage {
            url: url.to_string(),
            alt: alt.to_string(),
        });
        self.outcomes.push(outcome);
        marker(self.images.len() - 1)
    }
}

/// The picture of `outcome` as a `data:` URL, if it was embedded.
fn data_url(outcome: ImageOutcome) -> Option<String> {
    let ImageOutcome::Embedded { mime, bytes } = outcome else {
        return None;
    };
    Some(files::data_url(mime, &bytes))
}

/// `text` safe inside an HTML or XML element or a double-quoted attribute.
pub(super) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// `html` with only what a chapter may show (spec 14).
fn sanitize(html: &str) -> String {
    ammonia::Builder::default()
        .add_url_schemes([MARKER_SCHEME, LINK_SCHEME])
        .add_generic_attributes(["id", "class", "style", "dir"])
        .clean(html)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chapter whose `<body>` is `body`.
    fn chapter(body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>t</title></head><body>{body}</body></html>"#
        )
    }

    /// The HTML of `xhtml`, with no image found.
    fn html_of(xhtml: &str) -> Result<String, ReadError> {
        let opf = crate::epub::package::Opf {
            chapters: Vec::new(),
            nav: None,
            ncx: None,
            fonts: Default::default(),
        };
        let links = Links {
            opf: &opf,
            chapter: "cap.xhtml",
        };
        let document = parse_chapter(xhtml)?;
        Ok(chapter_html(&document, &links, &mut |_| {
            ImageOutcome::Placeholder {
                reason: crate::display::Unshown::Missing,
                link: None,
            }
        }))
    }

    #[test]
    fn chapter_self_closing_elements_do_not_swallow_the_rest() {
        let html = html_of(&chapter("<div/><p>depois</p>")).unwrap();

        assert_eq!(html, "<div></div><p>depois</p>");
    }

    #[test]
    fn chapter_with_html_named_entities_opens() {
        let html = html_of(&chapter("<p>a&nbsp;b&mdash;caf&eacute;</p>")).unwrap();

        assert_eq!(html, "<p>a&nbsp;b—café</p>");
    }

    #[test]
    fn chapter_unknown_entity_stays_as_written() {
        let html = html_of(&chapter("<p>a&foo;b</p>")).unwrap();

        assert_eq!(html, "<p>a&amp;foo;b</p>");
    }

    #[test]
    fn chapter_scripts_handlers_and_forms_are_removed() {
        let body = r#"<script>alert(1)</script><p onclick="x()">a</p><form action="http://x"><input name="q"/><button>ir</button></form>"#;

        let html = html_of(&chapter(body)).unwrap();

        assert_eq!(html, "<p>a</p>ir");
    }

    #[test]
    fn chapter_keeps_id_class_style_lang_and_dir() {
        let body = r#"<p id="n1" class="poema" style="color: red" xml:lang="pt" dir="rtl">a</p>"#;

        let html = html_of(&chapter(body)).unwrap();

        assert_eq!(
            html,
            r#"<p id="n1" class="poema" style="color: red" lang="pt" dir="rtl">a</p>"#
        );
    }

    #[test]
    fn same_chapter_anchor_is_kept() {
        let html = html_of(&chapter(r##"<a href="#n1">1</a>"##)).unwrap();

        assert_eq!(html, r##"<a href="#n1" rel="noopener noreferrer">1</a>"##);
    }

    #[test]
    fn external_link_is_kept_for_the_ask_flow() {
        let body = r#"<a href="https://exemplo.com/x">s</a><a href="mailto:a@b.c">m</a>"#;

        let html = html_of(&chapter(body)).unwrap();

        assert_eq!(
            html,
            r#"<a href="https://exemplo.com/x" rel="noopener noreferrer">s</a><a href="mailto:a@b.c" rel="noopener noreferrer">m</a>"#
        );
    }

    #[test]
    fn link_to_a_non_chapter_resource_loses_its_href() {
        let body = r#"<a href="../Images/a.png">x</a><a href="javascript:alert(1)">y</a>"#;

        let html = html_of(&chapter(body)).unwrap();

        assert_eq!(
            html,
            r#"<a rel="noopener noreferrer">x</a><a rel="noopener noreferrer">y</a>"#
        );
    }
}
