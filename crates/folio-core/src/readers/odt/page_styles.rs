//! Page masters for the ODT composition path.

use std::collections::HashSet;

use super::super::Element;
use super::inlines::is_left_out;
use super::master_content::{OdtFramePlacement, OdtLine, OdtPageArea};
use super::page_geometry::{PageGeometry, geometry};
use super::styles::Styles;

pub(super) fn initial_master<'a>(
    content: &Element,
    document_styles: &'a Element,
    styles: &Styles,
) -> Option<&'a str> {
    let paragraph = first_paragraph(content.child("body")?.child("text")?);
    let style = paragraph.and_then(|paragraph| paragraph.attribute("style-name"));
    let selected = master_for_style(styles, style);
    let mut masters =
        master_elements(document_styles).filter_map(|element| element.attribute("name"));
    let first = masters.next()?;
    if Some(first) == selected {
        return Some(first);
    }
    masters.find(|name| Some(*name) == selected).or(Some(first))
}

fn master_for_style<'a>(styles: &'a Styles, name: Option<&str>) -> Option<&'a str> {
    styles
        .chain(name)
        .into_iter()
        .find_map(|style| style.master_page.as_deref())
}

fn collect_paragraphs<'a>(parent: &'a Element, paragraphs: &mut Vec<&'a Element>) {
    for child in parent.elements() {
        match child.name.as_str() {
            "p" | "h" => paragraphs.push(child),
            name if is_left_out(name) => {}
            _ => collect_paragraphs(child, paragraphs),
        }
    }
}

fn master_switches(
    content: &Element,
    document_styles: &Element,
    styles: &Styles,
) -> Vec<(usize, String)> {
    let Some(text) = content.child("body").and_then(|body| body.child("text")) else {
        return Vec::new();
    };
    let known = master_elements(document_styles)
        .filter_map(|master| master.attribute("name"))
        .collect::<HashSet<_>>();
    let mut paragraphs = Vec::new();
    collect_paragraphs(text, &mut paragraphs);
    paragraphs
        .into_iter()
        .enumerate()
        .skip(1)
        .filter_map(|(index, paragraph)| {
            let style = paragraph.attribute("style-name")?;
            let name = master_for_style(styles, Some(style))?;
            known.contains(name).then(|| (index, name.to_string()))
        })
        .collect()
}

fn first_paragraph(parent: &Element) -> Option<&Element> {
    parent
        .elements()
        .find_map(|child| match child.name.as_str() {
            "p" | "h" => Some(child),
            name if is_left_out(name) => None,
            _ => first_paragraph(child),
        })
}

pub(super) fn master_elements(styles: &Element) -> impl Iterator<Item = &Element> {
    styles
        .child("master-styles")
        .into_iter()
        .flat_map(Element::elements)
        .filter(|element| element.name == "master-page")
}

pub(super) fn following_master<'a>(
    master: &'a Element,
    document_styles: &'a Element,
) -> Option<&'a str> {
    master
        .attribute("next-style-name")
        .filter(|next| {
            master_elements(document_styles).any(|page| page.attribute("name") == Some(*next))
        })
        .or_else(|| master.attribute("name"))
}

/// The first page master and the style of the page immediately after it.
#[derive(Debug, PartialEq)]
pub struct OdtPageMaster {
    pub geometry: PageGeometry,
    pub header: OdtPageArea,
    pub body_lines: Vec<OdtLine>,
    pub body_frames: Vec<OdtFramePlacement>,
    pub footer: OdtPageArea,
    pub first_header: Option<OdtPageArea>,
    pub first_footer: Option<OdtPageArea>,
    pub switches: Vec<(usize, String)>,
    pub name: String,
    pub following: String,
}

pub(super) fn initial_page(
    content: &Element,
    document_styles: &Element,
    styles: &Styles,
) -> Option<OdtPageMaster> {
    let name = initial_master(content, document_styles, styles)?;
    let master =
        master_elements(document_styles).find(|page| page.attribute("name") == Some(name))?;
    Some(OdtPageMaster {
        header: OdtPageArea::default(),
        body_frames: super::master_content::frames_of(content, styles),
        body_lines: super::master_content::lines_of(content),
        footer: OdtPageArea::default(),
        first_header: None,
        first_footer: None,
        switches: master_switches(content, document_styles, styles),
        geometry: geometry(
            content,
            document_styles,
            master.attribute("page-layout-name"),
        ),
        name: name.to_string(),
        following: following_master(master, document_styles)?.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::Package;
    use super::super::styles::Styles;
    use super::super::test_odt::{NAMESPACES, odt_with};

    use super::super::read_odt_paged_source;
    use super::{PageGeometry, following_master, initial_master};

    #[test]
    fn selects_master_from_first_paragraph_style() {
        let styles = format!(
            r#"<office:document-styles {NAMESPACES}>
                <office:styles><style:style style:name="Parent" style:master-page-name="Second"/></office:styles>
                <office:master-styles><style:master-page style:name="First"/><style:master-page style:name="Second"/></office:master-styles>
            </office:document-styles>"#
        );
        let odt = odt_with(
            r#"<text:p text:style-name="Child">Opening</text:p>"#,
            r#"<style:style style:name="Child" style:parent-style-name="Parent"/>"#,
            &[("styles.xml", styles.as_bytes())],
        );
        let mut package = Package::open(&odt).unwrap();
        let content = package.xml("content.xml").unwrap();
        let document_styles = package.xml("styles.xml").unwrap();
        let styles = Styles::of(&content, Some(&document_styles));

        assert_eq!(
            initial_master(&content, &document_styles, &styles),
            Some("Second")
        );
    }

    #[test]
    fn repeats_master_without_a_successor() {
        let styles = format!(
            r#"<office:document-styles {NAMESPACES}>
                <office:master-styles><style:master-page style:name="First"/><style:master-page style:name="Second"/></office:master-styles>
            </office:document-styles>"#
        );
        let odt = odt_with("", "", &[("styles.xml", styles.as_bytes())]);
        let mut package = Package::open(&odt).unwrap();
        let document_styles = package.xml("styles.xml").unwrap();
        let master = document_styles
            .child("master-styles")
            .unwrap()
            .child("master-page")
            .unwrap();

        assert_eq!(following_master(master, &document_styles), Some("First"));
    }

    #[test]
    fn falls_back_when_page_layout_is_missing() {
        let styles = format!(
            r#"<office:document-styles {NAMESPACES}>
                <office:master-styles><style:master-page style:name="First" style:page-layout-name="Missing"/></office:master-styles>
            </office:document-styles>"#
        );
        let odt = odt_with("", "", &[("styles.xml", styles.as_bytes())]);

        let page = read_odt_paged_source(&odt).unwrap().master.unwrap();

        assert_eq!(page.geometry, PageGeometry::default());
    }

    #[test]
    fn selects_master_from_first_paragraph_inside_a_section() {
        let styles = format!(
            r#"<office:document-styles {NAMESPACES}>
                <office:styles><style:style style:name="Start" style:master-page-name="Second"/></office:styles>
                <office:master-styles><style:master-page style:name="First"/><style:master-page style:name="Second"/></office:master-styles>
            </office:document-styles>"#
        );
        let odt = odt_with(
            r#"<text:section><text:h text:style-name="Start">Opening</text:h></text:section>"#,
            "",
            &[("styles.xml", styles.as_bytes())],
        );

        let page = read_odt_paged_source(&odt).unwrap().master.unwrap();
        assert_eq!(page.name, "Second");
    }

    #[test]
    fn records_later_master_switch_at_the_styled_paragraph() {
        let styles = format!(
            r#"<office:document-styles {NAMESPACES}>
                <office:styles><style:style style:name="SectionStart" style:master-page-name="Second"/></office:styles>
                <office:master-styles><style:master-page style:name="First"/><style:master-page style:name="Second"/></office:master-styles>
            </office:document-styles>"#
        );
        let odt = odt_with(
            concat!(
                r#"<text:p>First page</text:p>"#,
                r#"<text:section><text:p text:style-name="SectionStart">New section</text:p></text:section>"#,
            ),
            "",
            &[("styles.xml", styles.as_bytes())],
        );

        let page = read_odt_paged_source(&odt).unwrap().master.unwrap();
        assert_eq!(page.switches, vec![(1, "Second".to_string())]);
    }
}
