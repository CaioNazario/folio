//! `draw:frame`: pictures and text boxes anchored in the text (spec 16).

use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use super::super::{Element, Node, Package, ReadError, image_mime};
use super::body::{Ctx, flow_blocks};
use super::inlines::is_left_out;
use crate::display::IMAGE_LIMIT;
use crate::model::Block;
use crate::size_limit::MAX_DOCUMENT_BYTES;

/// The pictures of the package, by their `xlink:href`, and how many bytes of
/// them the document already shows.
#[derive(Default)]
pub struct Media {
    pictures: HashMap<String, Vec<u8>>,
    shown: Cell<u64>,
}

impl Media {
    /// The picture `href`, when it has a known format and fits what is left
    /// of the document total; taking it counts it as shown.
    fn take(&self, href: &str) -> Option<(&'static str, Vec<u8>)> {
        let bytes = self.pictures.get(href)?;
        let mime = image_mime(bytes)?;
        let shown = self.shown.get() + bytes.len() as u64;
        if shown > MAX_DOCUMENT_BYTES {
            return None;
        }
        self.shown.set(shown);
        Some((mime, bytes.clone()))
    }

    /// Counts the picture bytes shown anew, for a second walk of the body.
    pub fn restart(&self) {
        self.shown.set(0);
    }

    fn has_known_format(&self, href: &str) -> bool {
        let known = |bytes: &Vec<u8>| image_mime(bytes).is_some();
        self.pictures.get(href).is_some_and(known)
    }
}

/// A piece of a paragraph cut at its frames.
pub enum Part<'a> {
    /// The paragraph, or what is left of it, without the frames.
    Content(Element),
    Frame(&'a Element),
}

/// The pictures `content` points to that the package holds.
pub fn media_of(package: &mut Package, content: &Element) -> Result<Media, ReadError> {
    media_in(package, [content])
}

/// Package resources shared by the body and the page masters.
pub(super) fn media_in<'a>(
    package: &mut Package,
    parts: impl IntoIterator<Item = &'a Element>,
) -> Result<Media, ReadError> {
    let mut media = Media::default();
    let mut read = HashSet::new();
    for image in parts.into_iter().flat_map(|part| part.descendants("image")) {
        let Some(href) = image.attribute("href") else {
            continue;
        };
        if !is_package_href(href) || !read.insert(href) {
            continue;
        }
        let bytes = package.bytes(href)?;
        if let Some(bytes) = bytes.filter(|bytes| bytes.len() as u64 <= IMAGE_LIMIT) {
            media.pictures.insert(href.to_string(), bytes);
        }
    }
    Ok(media)
}

fn is_package_href(href: &str) -> bool {
    let first = href.split('/').next().unwrap_or_default();
    !first.is_empty() && !first.contains(':') && !href.contains('\\')
}

/// Whether a `draw:frame` is anywhere inside `element`, notes and the
/// other left-out elements aside.
pub fn contains_frame(element: &Element) -> bool {
    let shown = element.elements().filter(|child| !is_left_out(&child.name));
    shown
        .into_iter()
        .any(|child| child.name == "frame" || contains_frame(child))
}

/// The frames inside `element`, in order, not looking inside a frame.
pub fn frames_in(element: &Element) -> Vec<&Element> {
    let mut frames = Vec::new();
    for child in element.elements().filter(|child| !is_left_out(&child.name)) {
        match child.name.as_str() {
            "frame" => frames.push(child),
            _ => frames.extend(frames_in(child)),
        }
    }
    frames
}

/// The paragraph `element` cut at each frame, the frames in their place.
pub fn split(element: &Element) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    let mut current = empty_like(element);
    for node in &element.children {
        match node {
            Node::Element(child) if child.name == "frame" => {
                flush(&mut parts, &mut current, element);
                parts.push(Part::Frame(child));
            }
            Node::Element(child) if !is_left_out(&child.name) && contains_frame(child) => {
                join(split(child), &mut parts, &mut current, element);
            }
            other => current.children.push(other.clone()),
        }
    }
    flush(&mut parts, &mut current, element);
    parts
}

fn join<'a>(
    inner: Vec<Part<'a>>,
    parts: &mut Vec<Part<'a>>,
    current: &mut Element,
    outer: &Element,
) {
    for part in inner {
        match part {
            Part::Content(piece) => current.children.push(Node::Element(piece)),
            frame @ Part::Frame(_) => {
                flush(parts, current, outer);
                parts.push(frame);
            }
        }
    }
}

fn empty_like(element: &Element) -> Element {
    Element {
        name: element.name.clone(),
        attributes: element.attributes.clone(),
        children: Vec::new(),
    }
}

fn flush<'a>(parts: &mut Vec<Part<'a>>, current: &mut Element, like: &Element) {
    if current.children.is_empty() {
        return;
    }
    parts.push(Part::Content(std::mem::replace(current, empty_like(like))));
}

/// The blocks a frame stands for: its text box, or its picture.
pub fn frame_blocks(frame: &Element, ctx: Ctx) -> Result<Vec<Block>, ReadError> {
    match frame.child("text-box") {
        Some(text_box) => flow_blocks(text_box, outside_lists(ctx)),
        None => Ok(image_of(frame, ctx.media).into_iter().collect()),
    }
}

/// The first picture of the frame the package holds in a known format (the
/// Writer saves an SVG first and a PNG to fall back on).
/// The context of a text box: it starts outside any list.
fn outside_lists(ctx: Ctx) -> Ctx {
    Ctx {
        list_style: None,
        depth: 0,
        ..ctx
    }
}

/// The picture a frame shows: the first `draw:image` the package holds in
/// a known format, with the frame's alternative text.
pub struct Picture {
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub alt: String,
}

pub fn picture_of(frame: &Element, media: &Media) -> Option<Picture> {
    let hrefs = frame
        .elements()
        .filter(|child| child.name == "image")
        .filter_map(|image| image.attribute("href"));
    let href = hrefs
        .into_iter()
        .find(|href| media.has_known_format(href))?;
    let (mime, bytes) = media.take(href)?;
    Some(Picture {
        mime,
        bytes,
        alt: alt_of(frame),
    })
}

fn image_of(frame: &Element, media: &Media) -> Option<Block> {
    let picture = picture_of(frame, media)?;
    Some(Block::Image {
        mime: picture.mime.to_string(),
        bytes: picture.bytes,
        alt: picture.alt,
    })
}

/// The `svg:desc` of the frame; without it, its `svg:title`.
fn alt_of(frame: &Element) -> String {
    let text = |name: &str| frame.child(name).map(Element::text);
    let described = text("desc").filter(|alt| !alt.trim().is_empty());
    described.or_else(|| text("title")).unwrap_or_default()
}
