//! Physical page dimensions and margins used by the ODT composition.

use super::super::Element;

const POINTS_PER_INCH: f64 = 72.0;
const POINTS_PER_CM: f64 = POINTS_PER_INCH / 2.54;
const MAX_PAGE_POINTS: f64 = 14_400.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageGeometry {
    pub width: f64,
    pub height: f64,
    pub margins: [f64; 4],
    pub header: f64,
    pub footer: f64,
}

impl Default for PageGeometry {
    fn default() -> Self {
        Self {
            width: 21.0 * POINTS_PER_CM,
            height: 29.7 * POINTS_PER_CM,
            margins: [2.5 * POINTS_PER_CM; 4],
            header: 0.0,
            footer: 0.0,
        }
    }
}

pub(super) fn geometry(
    content: &Element,
    document_styles: &Element,
    layout_name: Option<&str>,
) -> PageGeometry {
    [content, document_styles]
        .into_iter()
        .filter_map(|document| document.child("automatic-styles"))
        .flat_map(Element::elements)
        .find(|element| element.name == "page-layout" && element.attribute("name") == layout_name)
        .and_then(layout_geometry)
        .unwrap_or_default()
}

fn layout_geometry(layout: &Element) -> Option<PageGeometry> {
    let mut page = properties(layout.child("page-layout-properties")?)?;
    page.header = area_height(layout.child("header-style"), "margin-bottom");
    page.footer = area_height(layout.child("footer-style"), "margin-top");
    let body_height = page.height - page.margins[0] - page.margins[2] - page.header - page.footer;
    (body_height > 0.0).then_some(page)
}

fn area_height(area: Option<&Element>, gap: &str) -> f64 {
    area.and_then(|area| area.child("header-footer-properties"))
        .map_or(0.0, |style| {
            let height = measure(style, "height", measure(style, "min-height", 0.0));
            height + measure(style, gap, 0.0)
        })
}

fn properties(element: &Element) -> Option<PageGeometry> {
    let mut width = length(element.attribute("page-width")?)?;
    let mut height = length(element.attribute("page-height")?)?;
    if element.attribute("print-orientation") == Some("landscape") && width < height {
        std::mem::swap(&mut width, &mut height);
    }
    let default = measure(element, "margin", PageGeometry::default().margins[0]);
    let margins = ["margin-top", "margin-right", "margin-bottom", "margin-left"]
        .map(|side| measure(element, side, default));
    let usable_space = margins[1] + margins[3] < width && margins[0] + margins[2] < height;
    (usable_space && width <= MAX_PAGE_POINTS && height <= MAX_PAGE_POINTS).then_some(
        PageGeometry {
            width,
            height,
            margins,
            ..PageGeometry::default()
        },
    )
}

fn measure(element: &Element, property: &str, default: f64) -> f64 {
    element
        .attribute(property)
        .and_then(length)
        .unwrap_or(default)
}

fn length(raw: &str) -> Option<f64> {
    signed_length(raw).filter(|points| *points >= 0.0)
}

pub(super) fn signed_length(raw: &str) -> Option<f64> {
    let raw = raw.trim();
    if raw == "0" {
        return Some(0.0);
    }
    let units = [
        ("cm", POINTS_PER_CM),
        ("mm", POINTS_PER_INCH / 25.4),
        ("in", POINTS_PER_INCH),
        ("pt", 1.0),
    ];
    let (value, factor) = units
        .into_iter()
        .find_map(|(unit, factor)| Some((raw.strip_suffix(unit)?, factor)))?;
    let points = value.parse::<f64>().ok()? * factor;
    points.is_finite().then_some(points)
}
