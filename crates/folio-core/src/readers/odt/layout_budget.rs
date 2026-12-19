//! Bound the XML work admitted to paginated composition before text expansion.

use super::super::{Element, Node, ReadError};
use super::inlines::space_count;

const MAX_NODES: usize = 65_536;
const MAX_TEXT_BYTES: usize = 2 * 1024 * 1024;

pub(super) fn check<'a>(parts: impl IntoIterator<Item = &'a Element>) -> Result<(), ReadError> {
    let mut budget = Budget::default();
    parts.into_iter().try_for_each(|part| budget.element(part))
}

#[derive(Default)]
struct Budget {
    nodes: usize,
    bytes: usize,
}

impl Budget {
    fn element(&mut self, element: &Element) -> Result<(), ReadError> {
        let attributes = element
            .attributes
            .iter()
            .map(|(_, value)| value.len())
            .sum();
        self.add(attributes)?;
        if element.name == "s" {
            self.add(space_count(element))?;
        }
        element.children.iter().try_for_each(|child| match child {
            Node::Text(text) => self.add(text.len()),
            Node::Element(element) => self.element(element),
        })
    }

    fn add(&mut self, bytes: usize) -> Result<(), ReadError> {
        self.nodes += 1;
        self.bytes += bytes;
        if self.nodes > MAX_NODES || self.bytes > MAX_TEXT_BYTES {
            return Err(ReadError::Failed("ODT layout input limit exceeded".into()));
        }
        Ok(())
    }
}
