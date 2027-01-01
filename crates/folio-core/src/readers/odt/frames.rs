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

/// The attribute bytes the pieces of cut paragraphs may still copy, over a
/// whole document: each piece repeats those of the element it was cut from.
pub(super) struct Copies(Cell<u64>);

impl Copies {
    pub fn new(max_bytes: u64) -> Self {
        Self(Cell::new(max_bytes))
    }
}

impl Default for Copies {
    fn default() -> Self {
        Self::new(MAX_DOCUMENT_BYTES)
    }
}

/// The paragraph `element` cut at each frame, the frames in their place.
pub(super) fn split<'a>(element: &'a Element, copies: &Copies) -> Result<Vec<Part<'a>>, ReadError> {
    let mut parts = Vec::new();
    let mut current = empty_like(element, copies)?;
    for node in &element.children {
        match node {
            Node::Element(child) if child.name == "frame" => {
                flush(&mut parts, &mut current, element, copies)?;
                parts.push(Part::Frame(child));
            }
            Node::Element(child) if !is_left_out(&child.name) && contains_frame(child) => {
                let inner = split(child, copies)?;
                join(inner, &mut parts, &mut current, element, copies)?;
            }
            other => current.children.push(other.clone()),
        }
    }
    flush(&mut parts, &mut current, element, copies)?;
    Ok(parts)
}

fn join<'a>(
    inner: Vec<Part<'a>>,
    parts: &mut Vec<Part<'a>>,
    current: &mut Element,
    outer: &Element,
    copies: &Copies,
) -> Result<(), ReadError> {
    for part in inner {
        match part {
            Part::Content(piece) => current.children.push(Node::Element(piece)),
            frame @ Part::Frame(_) => {
                flush(parts, current, outer, copies)?;
                parts.push(frame);
            }
        }
    }
    Ok(())
}

/// What the readers look up in an element that holds a frame: the style of a
/// paragraph or span, and the target of a link.
const PIECE_ATTRIBUTES: [&str; 2] = ["style-name", "href"];

/// Far past the name of any element the readers know: a longer one is left
/// out of the pieces, which the readers treat the same.
const LONGEST_PIECE_NAME: usize = 64;

impl Copies {
    fn take(&self, bytes: u64) -> Result<(), ReadError> {
        let left = self.0.get().checked_sub(bytes);
        let refused = || ReadError::Failed("cut paragraphs repeat too much".into());
        self.0.set(left.ok_or_else(refused)?);
        Ok(())
    }
}

fn empty_like(element: &Element, copies: &Copies) -> Result<Element, ReadError> {
    let read = |(name, _): &&(String, String)| PIECE_ATTRIBUTES.contains(&name.as_str());
    // Counted before they are copied.
    let kept = element.attributes.iter().filter(read);
    let bytes = kept.clone().map(|(_, value)| value.len() as u64).sum();
    copies.take(bytes)?;
    let name = if element.name.len() <= LONGEST_PIECE_NAME {
        element.name.clone()
    } else {
        String::new()
    };
    Ok(Element {
        name,
        attributes: kept.cloned().collect(),
        children: Vec::new(),
    })
}

fn flush<'a>(
    parts: &mut Vec<Part<'a>>,
    current: &mut Element,
    like: &Element,
    copies: &Copies,
) -> Result<(), ReadError> {
    if current.children.is_empty() {
        return Ok(());
    }
    let next = empty_like(like, copies)?;
    parts.push(Part::Content(std::mem::replace(current, next)));
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readers::parse_with_entities;

    /// A paragraph with `attributes`, cut by `frames` frames.
    fn paragraph(attributes: &str, frames: usize) -> Element {
        let body = "x<frame/>".repeat(frames);
        let document = format!("<d><p {attributes}>{body}</p></d>");
        let document = parse_with_entities(&document, |_| None).unwrap();
        document.child("p").unwrap().clone()
    }

    #[test]
    fn a_paragraph_split_by_many_frames_does_not_copy_its_attributes_each_time() {
        let attributes = format!(r#"style-name="PB" junk="{}""#, "a".repeat(1000));

        let paragraph = paragraph(&attributes, 50);

        let parts = split(&paragraph, &Copies::default()).unwrap();

        let copied: Vec<_> = parts.iter().filter_map(piece_attributes).collect();
        assert_eq!(copied, vec![vec![("style-name", 2)]; 50]);
    }

    /// The attributes of a piece of text, by name and size.
    fn piece_attributes<'a>(part: &'a Part) -> Option<Vec<(&'a str, usize)>> {
        let Part::Content(piece) = part else {
            return None;
        };
        let attributes = piece.attributes.iter();
        Some(attributes.map(|(k, v)| (k.as_str(), v.len())).collect())
    }

    #[test]
    fn a_link_split_into_too_much_text_is_refused() {
        // 51 copies of the 1000 bytes of the target are made.
        let paragraph = paragraph(&format!(r#"href="{}""#, "a".repeat(1000)), 50);

        let split_within = |limit| split(&paragraph, &Copies::new(limit)).map(|p| p.len());

        let refused = Err(ReadError::Failed("cut paragraphs repeat too much".into()));
        assert_eq!(
            [split_within(51_000), split_within(20_000)],
            [Ok(100), refused]
        );
    }

    #[test]
    fn a_long_element_name_is_not_copied_into_each_piece() {
        let name = "n".repeat(1000);
        let document = format!("<d><{name}>x<frame/>y</{name}></d>");
        let document = parse_with_entities(&document, |_| None).unwrap();
        let element = document.child(&name).unwrap();

        let parts = split(element, &Copies::default()).unwrap();

        let names: Vec<usize> = parts
            .iter()
            .filter_map(|part| match part {
                Part::Content(piece) => Some(piece.name.len()),
                Part::Frame(_) => None,
            })
            .collect();
        assert_eq!(names, [0, 0]);
    }
}
