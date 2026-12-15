//! The text and paragraph styles of `content.xml` and `styles.xml`, looked
//! up by their internal name (spec 16, "Estilos").

use std::collections::{HashMap, HashSet};

use super::super::Element;

/// How many styles of a chain are read, the style itself included.
const MAX_CHAIN: usize = 16;

const QUOTE_STYLE: &str = "Quotations";
const CODE_STYLE: &str = "Preformatted_20_Text";

/// What a style (and its ancestors) says about its text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Look {
    pub bold: bool,
    pub italic: bool,
    pub quote: bool,
    pub code: bool,
}

#[derive(Debug, Default)]
struct Style {
    parent: Option<String>,
    list_style: Option<String>,
    bold: Option<bool>,
    italic: Option<bool>,
}

/// The styles of a document: the automatic ones of `content.xml` first,
/// then the named ones of `styles.xml`.
#[derive(Debug, Default)]
pub struct Styles {
    automatic: HashMap<String, Style>,
    named: HashMap<String, Style>,
    automatic_lists: HashMap<String, HashSet<usize>>,
    named_lists: HashMap<String, HashSet<usize>>,
}

impl Styles {
    pub fn of(content: &Element, styles: Option<&Element>) -> Self {
        Self {
            automatic: styles_in(content.child("automatic-styles")),
            named: styles_in(styles.and_then(|s| s.child("styles"))),
            automatic_lists: list_styles_in(content.child("automatic-styles")),
            named_lists: list_styles_in(styles.and_then(|s| s.child("styles"))),
        }
    }

    /// Whether the list style `name` numbers its `level` (from 1); a missing
    /// style, or a bullet or image level, does not.
    pub fn is_ordered(&self, name: Option<&str>, level: usize) -> bool {
        let Some(name) = name else { return false };
        let levels = self
            .automatic_lists
            .get(name)
            .or_else(|| self.named_lists.get(name));
        levels.is_some_and(|levels| levels.contains(&level))
    }

    /// The list style the paragraph style `name`, or its nearest parent that
    /// has one, numbers its paragraphs with.
    pub fn paragraph_list_style(&self, name: Option<&str>) -> Option<&str> {
        let mut next = name;
        for _ in 0..MAX_CHAIN {
            let style = self.style(next?)?;
            if let Some(list_style) = style.list_style.as_deref() {
                return Some(list_style);
            }
            next = style.parent.as_deref();
        }
        None
    }

    fn style(&self, name: &str) -> Option<&Style> {
        self.automatic.get(name).or_else(|| self.named.get(name))
    }

    /// The look of the style `name`; a missing or unknown one has none.
    /// Each flag comes from the nearest style of the chain that sets it.
    pub fn look(&self, name: Option<&str>, parent_look: Look) -> Look {
        let mut look = Look {
            quote: parent_look.quote,
            code: parent_look.code,
            ..Look::default()
        };
        let (mut bold, mut italic) = (None, None);
        let mut next = name;
        for _ in 0..MAX_CHAIN {
            let Some(name) = next else { break };
            look.quote |= name == QUOTE_STYLE;
            look.code |= name == CODE_STYLE;
            let Some(style) = self.style(name) else { break };
            bold = bold.or(style.bold);
            italic = italic.or(style.italic);
            next = style.parent.as_deref();
        }
        look.bold = bold.unwrap_or(parent_look.bold);
        look.italic = italic.unwrap_or(parent_look.italic);
        look
    }
}

/// The levels each `text:list-style` numbers, by style name.
fn list_styles_in(container: Option<&Element>) -> HashMap<String, HashSet<usize>> {
    let styles = container.into_iter().flat_map(|c| c.elements());
    styles
        .filter(|element| element.name == "list-style")
        .filter_map(|element| {
            Some((
                element.attribute("name")?.to_string(),
                numbered_levels(element),
            ))
        })
        .collect()
}

fn numbered_levels(list_style: &Element) -> HashSet<usize> {
    let numbers = list_style
        .elements()
        .filter(|e| e.name == "list-level-style-number")
        .filter(|e| e.attribute("num-format").is_some_and(|f| !f.is_empty()));
    numbers
        .filter_map(|e| e.attribute("level")?.parse().ok())
        .collect()
}

fn styles_in(container: Option<&Element>) -> HashMap<String, Style> {
    let styles = container.into_iter().flat_map(|c| c.elements());
    styles
        .filter(|element| element.name == "style")
        .filter_map(|element| Some((element.attribute("name")?.to_string(), style_of(element))))
        .collect()
}

fn style_of(element: &Element) -> Style {
    let properties = element.child("text-properties");
    Style {
        parent: element.attribute("parent-style-name").map(str::to_string),
        list_style: element.attribute("list-style-name").map(str::to_string),
        bold: properties
            .and_then(|p| p.attribute("font-weight"))
            .map(is_bold),
        italic: properties
            .and_then(|p| p.attribute("font-style"))
            .map(is_italic),
    }
}

fn is_bold(weight: &str) -> bool {
    weight == "bold" || weight.parse::<u32>().is_ok_and(|w| w >= 600)
}

fn is_italic(style: &str) -> bool {
    style == "italic" || style == "oblique"
}
