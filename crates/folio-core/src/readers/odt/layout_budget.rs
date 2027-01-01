//! Bound the XML work admitted to paginated composition before text expansion.

use super::super::{Element, Node, ReadError};
use super::inlines::space_count;

/// The most a body may hold, once its `text:s` are expanded.
#[derive(Debug, Clone, Copy)]
pub(super) struct Limits {
    nodes: usize,
    bytes: usize,
}

/// What paginated composition takes, to open and convert.
pub(super) const COMPOSITION: Limits = Limits {
    nodes: 65_536,
    bytes: 2 * 1024 * 1024,
};

/// What counting the pages of an unopened file takes.
pub(super) const PAGE_COUNT: Limits = Limits {
    nodes: 1_000_000,
    bytes: 32 * 1024 * 1024,
};

/// The most styles a page count builds the table of: each one takes about a
/// kilobyte there, however few bytes declare it.
const MAX_PAGE_COUNT_STYLES: usize = 50_000;

/// Refuses, before the style table is built, more styles than a page count
/// takes. Composing is held far lower by its node budget.
pub(super) fn check_styles(content: &Element, styles: Option<&Element>) -> Result<(), ReadError> {
    let containers = [
        content.child("automatic-styles"),
        styles.and_then(|styles| styles.child("styles")),
    ];
    let declared = containers.into_iter().flatten().flat_map(Element::elements);
    if declared.filter(|element| element.name == "style").count() > MAX_PAGE_COUNT_STYLES {
        return Err(ReadError::Failed("ODT style limit exceeded".into()));
    }
    Ok(())
}

pub(super) fn check<'a>(
    parts: impl IntoIterator<Item = &'a Element>,
    limits: Limits,
) -> Result<(), ReadError> {
    let mut budget = Budget {
        limits,
        nodes: 0,
        bytes: 0,
    };
    parts.into_iter().try_for_each(|part| budget.element(part))
}

struct Budget {
    limits: Limits,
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
        if self.nodes > self.limits.nodes || self.bytes > self.limits.bytes {
            return Err(ReadError::Failed("ODT layout input limit exceeded".into()));
        }
        Ok(())
    }
}
