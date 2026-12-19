//! The text and paragraph styles of `content.xml` and `styles.xml`, looked
//! up by their internal name (spec 16, "Estilos").

use std::collections::{HashMap, HashSet};

use super::super::Element;
use super::page_geometry::signed_length;
use super::paragraph_style::ParagraphProperties;
use super::visual::FaceProperties;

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

/// A `fo:font-size`: absolute, or relative to the size of the parent style.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FontSize {
    Points(f32),
    Percent(f32),
}

#[derive(Debug, Default)]
pub struct Style {
    parent: Option<String>,
    list_style: Option<String>,
    pub master_page: Option<String>,
    pub graphic_reference: [Option<String>; 2],
    pub run_through: Option<bool>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub font_size: Option<FontSize>,
    pub font_name: Option<String>,
    pub(super) visual_face: FaceProperties,
    pub(super) paragraph: ParagraphProperties,
    /// The `style:column-width` of a table column, in points.
    column_width: Option<f32>,
    /// Whether a table cell draws a border.
    bordered: Option<bool>,
    break_before: Option<bool>,
    break_after: Option<bool>,
}

/// The styles of a document: the automatic ones of `content.xml` first,
/// then the named ones of `styles.xml`.
#[derive(Debug, Default)]
pub struct Styles {
    automatic: HashMap<String, Style>,
    named: HashMap<String, Style>,
    /// The `style:default-style` of the paragraph family.
    default: Style,
    /// The `svg:font-family` of each `style:font-face`, by name.
    fonts: HashMap<String, String>,
    automatic_lists: HashMap<String, HashSet<usize>>,
    named_lists: HashMap<String, HashSet<usize>>,
}

impl Styles {
    pub fn of(content: &Element, styles: Option<&Element>) -> Self {
        Self {
            automatic: styles_in(content.child("automatic-styles")),
            named: styles_in(styles.and_then(|s| s.child("styles"))),
            default: default_style(styles),
            fonts: fonts_in([Some(content), styles]),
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

    /// Whether a paragraph of the style `name` starts and ends on a new
    /// page; the nearest style of the chain that says it decides each.
    pub fn page_breaks(&self, name: Option<&str>) -> (bool, bool) {
        let (mut before, mut after) = (None, None);
        let mut next = name;
        for _ in 0..MAX_CHAIN {
            let Some(style) = next.and_then(|name| self.style(name)) else {
                break;
            };
            before = before.or(style.break_before);
            after = after.or(style.break_after);
            next = style.parent.as_deref();
        }
        (before.unwrap_or(false), after.unwrap_or(false))
    }

    /// The style `name` and its parents, nearest first, ending with the
    /// default style of paragraphs.
    pub fn chain(&self, name: Option<&str>) -> Vec<&Style> {
        let mut chain = self.named_chain(name);
        chain.push(&self.default);
        chain
    }

    pub(super) fn named_chain(&self, name: Option<&str>) -> Vec<&Style> {
        let mut chain = Vec::new();
        let mut next = name;
        for _ in 0..MAX_CHAIN {
            let Some(style) = next.and_then(|name| self.style(name)) else {
                break;
            };
            chain.push(style);
            next = style.parent.as_deref();
        }
        chain
    }

    /// The width of the table column style `name`, in points.
    pub fn column_width(&self, name: Option<&str>) -> Option<f32> {
        self.named_chain(name)
            .iter()
            .find_map(|style| style.column_width)
    }

    /// Whether the table cell style `name` draws a border.
    pub fn is_bordered(&self, name: Option<&str>) -> bool {
        let chain = self.named_chain(name);
        chain
            .iter()
            .find_map(|style| style.bordered)
            .unwrap_or(false)
    }

    /// Whether a style called `name` exists.
    pub fn has_style(&self, name: &str) -> bool {
        self.style(name).is_some()
    }

    /// The font family the declaration `name` stands for, quotes off.
    pub fn font_family(&self, name: &str) -> Option<&str> {
        let family = self.fonts.get(name)?;
        Some(family.trim_matches(|c| c == '\'' || c == '"'))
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

/// The default style of the paragraph family, in `office:styles`.
fn default_style(styles: Option<&Element>) -> Style {
    let container = styles.and_then(|s| s.child("styles"));
    let mut defaults = container.into_iter().flat_map(|c| c.elements());
    defaults
        .find(|e| e.name == "default-style" && e.attribute("family") == Some("paragraph"))
        .map(style_of)
        .unwrap_or_default()
}

/// The font declarations of the roots of the parts, by name.
fn fonts_in<'a>(roots: impl IntoIterator<Item = Option<&'a Element>>) -> HashMap<String, String> {
    let decls = roots
        .into_iter()
        .flatten()
        .filter_map(|r| r.child("font-face-decls"));
    decls
        .flat_map(Element::elements)
        .filter(|face| face.name == "font-face")
        .filter_map(|face| Some((face.attribute("name")?, face.attribute("font-family")?)))
        .map(|(name, family)| (name.to_string(), family.to_string()))
        .collect()
}

fn font_size_of(value: &str) -> Option<FontSize> {
    if let Some(points) = value.strip_suffix("pt") {
        return points.parse().ok().map(FontSize::Points);
    }
    let percent = value.strip_suffix('%')?;
    percent.parse().ok().map(FontSize::Percent)
}

fn style_of(element: &Element) -> Style {
    let properties = element.child("text-properties");
    let graphic = |name| element.child("graphic-properties")?.attribute(name);
    let paragraph = element.child("paragraph-properties");
    let page = |name: &str| Some(paragraph?.attribute(name)? == "page");
    Style {
        paragraph: ParagraphProperties::of(paragraph),
        break_before: page("break-before"),
        break_after: page("break-after"),
        parent: element.attribute("parent-style-name").map(str::to_string),
        list_style: element.attribute("list-style-name").map(str::to_string),
        master_page: element.attribute("master-page-name").map(str::to_string),
        graphic_reference: ["horizontal-rel", "vertical-rel"]
            .map(|name| graphic(name).map(str::to_owned)),
        column_width: column_width(element),
        bordered: bordered(element),
        run_through: graphic("wrap").map(|value| value == "run-through"),
        ..text_face(properties)
    }
}

fn column_width(element: &Element) -> Option<f32> {
    let width = element
        .child("table-column-properties")?
        .attribute("column-width")?;
    signed_length(width).map(|points| points as f32)
}

/// Whether the cell properties set a border other than `none`; none when
/// they say nothing about borders.
fn bordered(element: &Element) -> Option<bool> {
    let properties = element.child("table-cell-properties")?;
    let sides = [
        "border",
        "border-top",
        "border-bottom",
        "border-left",
        "border-right",
    ];
    let values: Vec<_> = sides
        .iter()
        .filter_map(|side| properties.attribute(side))
        .collect();
    (!values.is_empty()).then(|| values.iter().any(|v| v.trim() != "none"))
}

fn text_face(properties: Option<&Element>) -> Style {
    Style {
        bold: properties
            .and_then(|p| p.attribute("font-weight"))
            .map(is_bold),
        italic: properties
            .and_then(|p| p.attribute("font-style"))
            .map(is_italic),
        font_size: properties.and_then(|p| font_size_of(p.attribute("font-size")?)),
        font_name: properties
            .and_then(|p| p.attribute("font-name"))
            .map(str::to_string),
        visual_face: FaceProperties::of(properties),
        ..Style::default()
    }
}

fn is_bold(weight: &str) -> bool {
    weight == "bold" || weight.parse::<u32>().is_ok_and(|w| w >= 600)
}

fn is_italic(style: &str) -> bool {
    style == "italic" || style == "oblique"
}
