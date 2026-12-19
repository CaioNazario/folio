use super::super::Element;
use super::page_geometry::signed_length;
use super::styles::Style;
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParagraphStyle {
    pub alignment: Option<ParagraphAlignment>,
    pub line_height: Option<ParagraphLength>,
    pub indents: [Option<ParagraphLength>; 3],
    pub spacing: [Option<ParagraphLength>; 2],
    pub tab_distance: Option<f64>,
    pub tab_stops: Arc<[TabStop]>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParagraphAlignment {
    Start,
    End,
    Left,
    Right,
    Center,
    Justify,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParagraphLength {
    Points(f64),
    Ratio(f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabStop {
    pub position: f64,
    pub alignment: TabAlignment,
    pub leader: Option<char>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TabAlignment {
    Left,
    Right,
    Center,
    Character(char),
}

#[derive(Debug, Default)]
pub(super) struct ParagraphProperties {
    appearance: ParagraphStyle,
    declares_stops: bool,
}

impl ParagraphProperties {
    pub(super) fn of(element: Option<&Element>) -> Self {
        let attr = |name| element.and_then(|node| node.attribute(name));
        let length = |name| attr(name).and_then(paragraph_length);
        let tabs = element.and_then(|node| node.child("tab-stops"));
        Self {
            appearance: ParagraphStyle {
                alignment: attr("text-align").and_then(alignment),
                line_height: length("line-height").filter(|height| height.is_positive()),
                indents: ["margin-left", "margin-right", "text-indent"].map(length),
                spacing: ["margin-top", "margin-bottom"].map(length),
                tab_distance: attr("tab-stop-distance")
                    .and_then(signed_length)
                    .filter(|distance| *distance > 0.0),
                tab_stops: tabs.map_or_else(Arc::default, tab_stops),
            },
            declares_stops: tabs.is_some(),
        }
    }
}

pub(super) fn properties(chain: &[&Style]) -> ParagraphStyle {
    let appearances = || chain.iter().map(|style| &style.paragraph.appearance);
    ParagraphStyle {
        alignment: appearances().find_map(|style| style.alignment),
        line_height: appearances().find_map(|style| style.line_height),
        indents: [0, 1, 2].map(|index| appearances().find_map(|style| style.indents[index])),
        spacing: [0, 1].map(|index| appearances().find_map(|style| style.spacing[index])),
        tab_distance: appearances().find_map(|style| style.tab_distance),
        tab_stops: chain
            .iter()
            .find(|style| style.paragraph.declares_stops)
            .map_or_else(Arc::default, |style| {
                style.paragraph.appearance.tab_stops.clone()
            }),
    }
}

fn alignment(raw: &str) -> Option<ParagraphAlignment> {
    Some(match raw {
        "start" => ParagraphAlignment::Start,
        "end" => ParagraphAlignment::End,
        "left" => ParagraphAlignment::Left,
        "right" => ParagraphAlignment::Right,
        "center" => ParagraphAlignment::Center,
        "justify" => ParagraphAlignment::Justify,
        _ => return None,
    })
}

fn paragraph_length(raw: &str) -> Option<ParagraphLength> {
    let Some(percent) = raw.trim().strip_suffix('%') else {
        return signed_length(raw).map(ParagraphLength::Points);
    };
    let ratio = percent.parse::<f64>().ok()? / 100.0;
    ratio.is_finite().then_some(ParagraphLength::Ratio(ratio))
}

impl ParagraphLength {
    fn is_positive(self) -> bool {
        match self {
            Self::Points(value) | Self::Ratio(value) => value > 0.0,
        }
    }
}

fn tab_stops(container: &Element) -> Arc<[TabStop]> {
    let mut stops: Vec<_> = container
        .elements()
        .filter(|element| element.name == "tab-stop")
        .filter_map(tab_stop)
        .collect();
    stops.sort_by(|left, right| left.position.total_cmp(&right.position));
    stops.into()
}

fn tab_stop(element: &Element) -> Option<TabStop> {
    let position = signed_length(element.attribute("position")?)?;
    if position < 0.0 {
        return None;
    }
    let alignment = match element.attribute("type") {
        Some("right") => TabAlignment::Right,
        Some("center") => TabAlignment::Center,
        Some("char") => TabAlignment::Character(first_char(element, "char").unwrap_or('.')),
        None | Some("left") => TabAlignment::Left,
        _ => return None,
    };
    Some(TabStop {
        position,
        alignment,
        leader: first_char(element, "leader-text"),
    })
}

fn first_char(element: &Element, attribute: &str) -> Option<char> {
    element.attribute(attribute)?.chars().next()
}
