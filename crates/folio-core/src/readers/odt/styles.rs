//! The text and paragraph styles of `content.xml` and `styles.xml`, looked
//! up by their internal name (spec 16, "Estilos").

use std::collections::HashMap;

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
    bold: Option<bool>,
    italic: Option<bool>,
}

/// The styles of a document: the automatic ones of `content.xml` first,
/// then the named ones of `styles.xml`.
#[derive(Debug, Default)]
pub struct Styles {
    automatic: HashMap<String, Style>,
    named: HashMap<String, Style>,
}

impl Styles {
    pub fn of(content: &Element, styles: Option<&Element>) -> Self {
        Self {
            automatic: styles_in(content.child("automatic-styles")),
            named: styles_in(styles.and_then(|s| s.child("styles"))),
        }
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
            let style = self.automatic.get(name).or_else(|| self.named.get(name));
            let Some(style) = style else { break };
            bold = bold.or(style.bold);
            italic = italic.or(style.italic);
            next = style.parent.as_deref();
        }
        look.bold = bold.unwrap_or(parent_look.bold);
        look.italic = italic.unwrap_or(parent_look.italic);
        look
    }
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
