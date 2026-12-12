//! A small XML tree of the parts of a package. Element and attribute names
//! keep only their local name (`w:p` is `p`): the readers look at one
//! vocabulary per part, so prefixes add nothing.

use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::readers::ReadError;

/// An element with its attributes and children.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Element(Element),
    Text(String),
}

impl Element {
    /// The value of the attribute with local name `name`.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// The child elements, in order.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        })
    }

    /// The first child element named `name`.
    pub fn child(&self, name: &str) -> Option<&Element> {
        self.elements().find(|element| element.name == name)
    }

    /// Every element named `name` below this one, in document order.
    pub fn descendants(&self, name: &str) -> Vec<&Element> {
        let mut found = Vec::new();
        for child in self.elements() {
            if child.name == name {
                found.push(child);
            }
            found.extend(child.descendants(name));
        }
        found
    }

    /// The text directly inside this element.
    pub fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|node| match node {
                Node::Text(text) => Some(text.as_str()),
                Node::Element(_) => None,
            })
            .collect()
    }
}

/// The deepest element nesting accepted. Real parts stay far below it; past
/// it the tree would overflow the stack when walked or dropped.
const MAX_DEPTH: usize = 256;

/// Resolves a named entity beyond the five of XML.
pub type Entities = fn(&str) -> Option<&'static str>;

/// The root element of `xml`; an entity beyond the five of XML fails.
pub fn parse(xml: &str) -> Result<Element, ReadError> {
    parse_with(xml, None)
}

/// The root element of `xml`, with the named entities of `named`; an entity
/// it does not know stays as written in text and is dropped in attributes.
pub fn parse_with_entities(xml: &str, named: Entities) -> Result<Element, ReadError> {
    parse_with(xml, Some(named))
}

fn parse_with(xml: &str, named: Option<Entities>) -> Result<Element, ReadError> {
    let mut reader = Reader::from_str(xml);
    // The synthetic document node holds the root element.
    let mut stack = vec![Element::default()];
    loop {
        match reader.read_event().map_err(failed)? {
            Event::Start(start) => open(&mut stack, element_of(&start, named)?)?,
            Event::Empty(start) => {
                push_child(&mut stack, Node::Element(element_of(&start, named)?))
            }
            Event::End(_) => close(&mut stack)?,
            Event::Text(text) => push_text(&mut stack, &text.xml10_content()),
            Event::CData(data) => push_text(&mut stack, &data.xml10_content()),
            Event::GeneralRef(reference) => push_text(&mut stack, &resolve(&reference, named)?),
            Event::Eof => return root_of(stack),
            _ => {}
        }
    }
}

fn element_of(start: &BytesStart, named: Option<Entities>) -> Result<Element, ReadError> {
    let mut attributes = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute.map_err(failed)?;
        let value = attribute
            .normalized_value_with(XmlVersion::Implicit1_0, 1, |name| {
                resolve_predefined_entity(name).or_else(|| named.map(|n| n(name).unwrap_or("")))
            })
            .map_err(failed)?;
        let key = attribute.key.local_name();
        attributes.push((key.as_ref().to_string(), value.into_owned()));
    }
    Ok(Element {
        name: start.local_name().as_ref().to_string(),
        attributes,
        children: Vec::new(),
    })
}

fn push_child(stack: &mut [Element], node: Node) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    }
}

/// Text next to text is merged, so entities do not split it.
fn push_text(stack: &mut [Element], text: &str) {
    let Some(parent) = stack.last_mut() else {
        return;
    };
    if let Some(Node::Text(last)) = parent.children.last_mut() {
        last.push_str(text);
        return;
    }
    parent.children.push(Node::Text(text.to_string()));
}

/// Opens `element`; the synthetic document node is not a level.
fn open(stack: &mut Vec<Element>, element: Element) -> Result<(), ReadError> {
    if stack.len() > MAX_DEPTH {
        return Err(ReadError::Failed("nested too deep".into()));
    }
    stack.push(element);
    Ok(())
}

fn close(stack: &mut Vec<Element>) -> Result<(), ReadError> {
    let element = stack.pop().filter(|_| !stack.is_empty());
    let element = element.ok_or_else(|| ReadError::Failed("unbalanced end tag".into()))?;
    push_child(stack, Node::Element(element));
    Ok(())
}

fn resolve(reference: &BytesRef, named: Option<Entities>) -> Result<String, ReadError> {
    if let Some(ch) = reference.resolve_char_ref().map_err(failed)? {
        return Ok(ch.to_string());
    }
    let name = &**reference;
    if let Some(text) = resolve_predefined_entity(name) {
        return Ok(text.to_string());
    }
    let named = named.ok_or_else(|| ReadError::Failed(format!("unknown entity &{name};")))?;
    Ok(named(name).map_or_else(|| format!("&{name};"), str::to_string))
}

fn root_of(mut stack: Vec<Element>) -> Result<Element, ReadError> {
    if stack.len() != 1 {
        return Err(ReadError::Failed("unclosed element".into()));
    }
    let document = stack.remove(0);
    document
        .elements()
        .next()
        .cloned()
        .ok_or_else(|| ReadError::Failed("no root element".into()))
}

fn failed(error: impl std::fmt::Display) -> ReadError {
    ReadError::Failed(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nested(depth: usize) -> String {
        format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth))
    }

    #[test]
    fn parse_fails_past_max_depth() {
        let error = parse(&nested(300_000)).unwrap_err();

        assert_eq!(error, ReadError::Failed("nested too deep".into()));
    }

    #[test]
    fn parse_fails_one_level_past_max_depth() {
        let error = parse(&nested(MAX_DEPTH + 1)).unwrap_err();

        assert_eq!(error, ReadError::Failed("nested too deep".into()));
    }

    #[test]
    fn parse_accepts_xml_at_max_depth() {
        let root = parse(&nested(MAX_DEPTH)).unwrap();

        assert_eq!(root.name, "a");
    }
}
