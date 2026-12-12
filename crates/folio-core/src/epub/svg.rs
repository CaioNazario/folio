//! An SVG inside a chapter, written as an SVG document of its own (spec 14,
//! "Imagens"): shown through `<img>`, it runs no script and loads nothing.

use super::chapter::escape;
use crate::readers::{Element, Node};

const SVG: &str = "http://www.w3.org/2000/svg";
const XLINK: &str = "http://www.w3.org/1999/xlink";

/// `svg` as a document whose `<image>`s carry their pictures as the `data:`
/// URLs `embed` gives; an image `embed` has no URL for loses its address.
pub fn svg_document(svg: &Element, embed: &mut dyn FnMut(&str) -> Option<String>) -> String {
    let mut document = format!(r#"<svg xmlns="{SVG}" xmlns:xlink="{XLINK}""#);
    write_attributes(svg, embed, &mut document);
    write_content(svg, embed, &mut document);
    document
}

fn write_element(
    element: &Element,
    embed: &mut dyn FnMut(&str) -> Option<String>,
    out: &mut String,
) {
    out.push('<');
    out.push_str(&element.name);
    write_attributes(element, embed, out);
    write_content(element, embed, out);
}

fn write_content(
    element: &Element,
    embed: &mut dyn FnMut(&str) -> Option<String>,
    out: &mut String,
) {
    if element.children.is_empty() {
        return out.push_str("/>");
    }
    out.push('>');
    for child in &element.children {
        match child {
            Node::Text(text) => out.push_str(&escape(text)),
            Node::Element(child) => write_element(child, embed, out),
        }
    }
    out.push_str(&format!("</{}>", element.name));
}

/// The attributes, prefixes lost: the namespaces are declared on the root
/// again.
fn write_attributes(
    element: &Element,
    embed: &mut dyn FnMut(&str) -> Option<String>,
    out: &mut String,
) {
    for (key, value) in &element.attributes {
        if let Some(attribute) = attribute(&element.name, key, value, embed) {
            out.push_str(&attribute);
        }
    }
}

/// The attribute `key` as written, if it stays; an `<image>` address is
/// written as `xlink:href`.
fn attribute(
    element: &str,
    key: &str,
    value: &str,
    embed: &mut dyn FnMut(&str) -> Option<String>,
) -> Option<String> {
    match (element, key) {
        (_, "xmlns" | "xlink") => None,
        ("image", "href") => Some(format!(r#" xlink:href="{}""#, escape(&embed(value)?))),
        _ => Some(format!(r#" {key}="{}""#, escape(value))),
    }
}
