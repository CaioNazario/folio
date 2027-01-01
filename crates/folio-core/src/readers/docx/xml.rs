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
pub(super) const MAX_DEPTH: usize = 256;

/// The most nodes (elements, attributes and texts) of a package part read as a
/// tree under a limit: far past a real property or index part, and about
/// 265 MB of tree at most.
pub const MAX_PACKAGE_NODES: usize = 1_000_000;

/// Resolves a named entity beyond the five of XML.
pub type Entities = fn(&str) -> Option<&'static str>;

/// The root element of `xml`; an entity beyond the five of XML fails.
#[cfg(test)]
pub fn parse(xml: &str) -> Result<Element, ReadError> {
    parse_with(xml, None, usize::MAX)
}

/// The root element of `xml`, failing past `max_nodes` elements, attributes
/// and texts: each one costs memory of its own, however few bytes it takes.
/// An entity beyond the five of XML fails.
pub fn parse_within(xml: &str, max_nodes: usize) -> Result<Element, ReadError> {
    parse_with(xml, None, max_nodes)
}

/// [`parse_within`] for what sits at the start of a part: at the limit it
/// stops and gives the tree of what it read, the open elements closed. XML
/// broken before the limit still fails.
pub fn parse_head(xml: &str, max_nodes: usize) -> Result<Element, ReadError> {
    let mut budget = Budget::new(max_nodes);
    let mut stack = document();
    let read = read_tree(xml, None, &mut budget, &mut stack);
    if !budget.spent {
        read?;
        return root_of(stack);
    }
    while stack.len() > 1 {
        close(&mut stack)?;
    }
    root_of(stack)
}

/// The root element of `xml`, with the named entities of `named`; an entity
/// it does not know stays as written in text and is dropped in attributes.
pub fn parse_with_entities(xml: &str, named: Entities) -> Result<Element, ReadError> {
    parse_with(xml, Some(named), usize::MAX)
}

/// The nodes a tree may still take, and whether one more was asked for.
pub(super) struct Budget {
    left: usize,
    spent: bool,
}

impl Budget {
    pub(super) fn new(max_nodes: usize) -> Self {
        Self {
            left: max_nodes,
            spent: false,
        }
    }

    fn take(&mut self) -> Result<(), ReadError> {
        let left = self.left.checked_sub(1);
        self.spent = left.is_none();
        self.left = left.ok_or_else(too_many_nodes)?;
        Ok(())
    }
}

/// Logged here: what is left aside or cut short at the limit has no error to
/// report.
fn too_many_nodes() -> ReadError {
    log::warn!("an XML part has too many nodes");
    ReadError::Failed("too many XML nodes".into())
}

fn parse_with(xml: &str, named: Option<Entities>, max_nodes: usize) -> Result<Element, ReadError> {
    let mut stack = document();
    read_tree(xml, named, &mut Budget::new(max_nodes), &mut stack)?;
    root_of(stack)
}

/// The stack of a new tree: the synthetic document node, which holds the root
/// element.
fn document() -> Vec<Element> {
    vec![Element::default()]
}

/// Reads `xml` into the elements of `stack`, those still open on top.
fn read_tree(
    xml: &str,
    named: Option<Entities>,
    budget: &mut Budget,
    stack: &mut Vec<Element>,
) -> Result<(), ReadError> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().map_err(failed)? {
            Event::Start(start) => open(stack, element_of(&start, named, budget, |_| true)?)?,
            Event::Empty(start) => {
                let element = element_of(&start, named, budget, |_| true)?;
                push_child(stack, Node::Element(element));
            }
            Event::End(_) => close(stack)?,
            Event::Text(text) => push_text(stack, &text.xml10_content(), budget)?,
            Event::CData(data) => push_text(stack, &data.xml10_content(), budget)?,
            Event::GeneralRef(reference) => push_text(stack, &resolve(&reference, named)?, budget)?,
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

/// The element `start` opens, without children. Every attribute is checked,
/// and those whose local name `keeps` are kept.
pub(super) fn element_of(
    start: &BytesStart,
    named: Option<Entities>,
    budget: &mut Budget,
    mut keeps: impl FnMut(&str) -> bool,
) -> Result<Element, ReadError> {
    budget.take()?;
    let mut attributes = Vec::new();
    for attribute in start.attributes() {
        budget.take()?;
        let attribute = attribute.map_err(failed)?;
        let value = attribute
            .normalized_value_with(XmlVersion::Implicit1_0, 1, |name| {
                resolve_predefined_entity(name).or_else(|| named.map(|n| n(name).unwrap_or("")))
            })
            .map_err(failed)?;
        let key = attribute.key.local_name();
        if keeps(key.as_ref()) {
            attributes.push((key.as_ref().to_string(), value.into_owned()));
        }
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
fn push_text(stack: &mut [Element], text: &str, budget: &mut Budget) -> Result<(), ReadError> {
    let Some(parent) = stack.last_mut() else {
        return Ok(());
    };
    if let Some(Node::Text(last)) = parent.children.last_mut() {
        last.push_str(text);
        return Ok(());
    }
    budget.take()?;
    parent.children.push(Node::Text(text.to_string()));
    Ok(())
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

pub(super) fn resolve(reference: &BytesRef, named: Option<Entities>) -> Result<String, ReadError> {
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
    // Moved out, not cloned: a copy would double the memory of the tree.
    let root = stack
        .remove(0)
        .children
        .into_iter()
        .find_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        });
    root.ok_or_else(|| ReadError::Failed("no root element".into()))
}

pub(super) fn failed(error: impl std::fmt::Display) -> ReadError {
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
