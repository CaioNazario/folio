//! The inline content of a paragraph or heading.

use super::super::{Element, Node, merge_inlines};
use super::styles::{Look, Styles};
use crate::model::Inline;

/// The most spaces one `text:s` stands for.
const MAX_SPACES: usize = 1000;

/// Where the walk of a paragraph is: whether the last character was a
/// space (the XML whitespace after it is dropped), and the look of the
/// text being read.
struct Cursor<'a> {
    styles: &'a Styles,
    spaced: bool,
    look: Look,
}

/// The inlines of `element`, whose text starts with the `look` of its style.
pub fn inlines_of(element: &Element, styles: &Styles, look: Look) -> Vec<Inline> {
    let mut cursor = Cursor {
        styles,
        spaced: true,
        look,
    };
    merge_inlines(walk(element, &mut cursor))
}

/// Whether the element is left out of the model, with all it holds: notes,
/// comments, tracked changes and the recipe of an index.
pub fn is_left_out(name: &str) -> bool {
    matches!(name, "note" | "annotation" | "tracked-changes" | "forms")
        || name.ends_with("-source")
        || is_shape(name)
}

/// The drawing elements that are not a `draw:frame`.
fn is_shape(name: &str) -> bool {
    const SHAPES: [&str; 13] = [
        "custom-shape",
        "line",
        "rect",
        "ellipse",
        "circle",
        "polygon",
        "polyline",
        "path",
        "connector",
        "measure",
        "g",
        "caption",
        "regular-polygon",
    ];
    SHAPES.contains(&name)
}

/// The characters XML whitespace collapses: ODF leaves the others alone.
pub(super) fn is_xml_space(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\n' | '\r')
}

/// Whether the inlines show nothing: no text but spaces, and no break.
pub fn is_blank(inlines: &[Inline]) -> bool {
    inlines.iter().all(|inline| match inline {
        Inline::Text(text) | Inline::Code(text) => text.trim_matches(is_xml_space).is_empty(),
        Inline::Bold(inner) | Inline::Italic(inner) => is_blank(inner),
        Inline::Link { content, .. } => is_blank(content),
        Inline::LineBreak => false,
    })
}

fn walk(element: &Element, cursor: &mut Cursor) -> Vec<Inline> {
    let mut inlines = Vec::new();
    for node in &element.children {
        match node {
            Node::Text(text) => inlines.extend(leaf(collapse(text, &mut cursor.spaced), cursor)),
            Node::Element(child) => inlines.extend(inlines_in(child, cursor)),
        }
    }
    inlines
}

fn inlines_in(element: &Element, cursor: &mut Cursor) -> Vec<Inline> {
    match element.name.as_str() {
        name if is_left_out(name) => Vec::new(),
        // A frame is a block of its own, never text of the paragraph.
        "frame" => Vec::new(),
        "s" => leaf(spaces(element, cursor), cursor),
        "tab" => leaf(tab(cursor), cursor),
        "line-break" => vec![Inline::LineBreak],
        "span" => span(element, cursor),
        "a" => link(element, cursor),
        _ => walk(element, cursor),
    }
}

/// The content of a `text:span`, in the look of the span's style.
fn span(element: &Element, cursor: &mut Cursor) -> Vec<Inline> {
    let outer = cursor.look;
    let name = element.attribute("style-name");
    cursor.look = cursor.styles.look(name, outer);
    let inlines = walk(element, cursor);
    cursor.look = outer;
    inlines
}

/// A `text:a`: a link to its `xlink:href`, or just its content without one.
fn link(element: &Element, cursor: &mut Cursor) -> Vec<Inline> {
    let content = walk(element, cursor);
    match element.attribute("href") {
        Some(target) => vec![Inline::Link {
            target: target.to_string(),
            content: merge_inlines(content),
        }],
        None => content,
    }
}

/// `text` as an inline, bold and italic as the look says.
fn leaf(text: String, cursor: &Cursor) -> Vec<Inline> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut inline = Inline::Text(text);
    if cursor.look.italic {
        inline = Inline::Italic(vec![inline]);
    }
    if cursor.look.bold {
        inline = Inline::Bold(vec![inline]);
    }
    vec![inline]
}

/// `text` with each run of whitespace as one space, and none at the start.
pub(super) fn collapse(text: &str, spaced: &mut bool) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if is_xml_space(ch) && *spaced {
            continue;
        }
        *spaced = is_xml_space(ch);
        out.push(if *spaced { ' ' } else { ch });
    }
    out
}

fn spaces(element: &Element, cursor: &mut Cursor) -> String {
    cursor.spaced = false;
    " ".repeat(space_count(element))
}

pub(super) fn space_count(element: &Element) -> usize {
    let count = element.attribute("c").and_then(|c| c.parse().ok());
    count.unwrap_or(1).min(MAX_SPACES)
}

fn tab(cursor: &mut Cursor) -> String {
    cursor.spaced = false;
    if cursor.look.code { "\t" } else { " " }.to_string()
}
