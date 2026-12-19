use crate::model::Block;

use super::super::{Element, Node};
use super::page_styles::master_elements;
use super::styles::Styles;

#[derive(Debug, Default, PartialEq)]
pub struct OdtPageArea {
    pub blocks: Vec<Block>,
    pub text: Vec<Vec<OdtPageText>>,
    pub lines: Vec<OdtLine>,
    pub frames: Vec<OdtFramePlacement>,
}

pub(super) fn populate(
    document_styles: &Element,
    styles: &Styles,
    media: &super::frames::Media,
    page: &mut super::OdtPageMaster,
) -> Result<(), super::ReadError> {
    let Some(master) = master_elements(document_styles)
        .find(|master| master.attribute("name") == Some(&page.name))
    else {
        return Ok(());
    };
    let (header, footer) = (area(master, "header", false), area(master, "footer", false));
    page.header = read_area(header, styles, media)?;
    page.footer = read_area(footer, styles, media)?;
    page.first_header = distinct_area(master, "header", header)
        .map(|element| read_area(Some(element), styles, media))
        .transpose()?;
    page.first_footer = distinct_area(master, "footer", footer)
        .map(|element| read_area(Some(element), styles, media))
        .transpose()?;
    Ok(())
}

fn distinct_area<'a>(
    master: &'a Element,
    name: &str,
    regular: Option<&Element>,
) -> Option<&'a Element> {
    area(master, name, true)
        .filter(|first| regular.is_none_or(|element| !std::ptr::eq(*first, element)))
}

fn area<'a>(master: &'a Element, name: &str, first: bool) -> Option<&'a Element> {
    let first_name = if name == "header" {
        "header-first"
    } else {
        "footer-first"
    };
    first
        .then(|| master.child(first_name))
        .flatten()
        .or_else(|| master.child(name))
}

fn read_area(
    element: Option<&Element>,
    styles: &Styles,
    media: &super::frames::Media,
) -> Result<OdtPageArea, super::ReadError> {
    let Some(element) = element else {
        return Ok(OdtPageArea::default());
    };
    Ok(OdtPageArea {
        blocks: super::body::blocks_of(element, styles, media)?,
        lines: lines_of(element),
        text: element
            .descendants("p")
            .into_iter()
            .map(page_text)
            .collect(),
        frames: frames_of(element, styles),
    })
}

#[derive(Debug, PartialEq)]
pub struct OdtFramePlacement {
    pub offset: [f64; 2],
    pub size: [Option<f64>; 2],
    pub anchor: Option<String>,
    pub relative_to: [Option<String>; 2],
    pub run_through: bool,
}

pub(super) fn frames_of(element: &Element, styles: &Styles) -> Vec<OdtFramePlacement> {
    super::frames::frames_in(element)
        .into_iter()
        .filter(|frame| frame.child("image").is_some())
        .map(|frame| frame_placement(frame, styles))
        .collect()
}

fn frame_placement(frame: &Element, styles: &Styles) -> OdtFramePlacement {
    let graphic = styles.chain(frame.attribute("style-name"));
    let axis = |index: usize| {
        graphic
            .iter()
            .find_map(|style| style.graphic_reference[index].clone())
    };
    OdtFramePlacement {
        offset: frame_offset(frame),
        size: ["width", "height"].map(|name| frame_length(frame, name).filter(|size| *size > 0.0)),
        anchor: frame.attribute("anchor-type").map(str::to_owned),
        relative_to: [axis(0), axis(1)],
        run_through: graphic
            .iter()
            .find_map(|style| style.run_through)
            .unwrap_or(false),
    }
}

fn frame_offset(frame: &Element) -> [f64; 2] {
    ["x", "y"].map(|name| frame_length(frame, name).unwrap_or_default())
}

fn frame_length(frame: &Element, name: &str) -> Option<f64> {
    frame
        .attribute(name)
        .and_then(super::page_geometry::signed_length)
}

#[derive(Debug, PartialEq)]
pub enum OdtPageText {
    Text(String),
    PageNumber,
}

fn page_text(paragraph: &Element) -> Vec<OdtPageText> {
    let mut runs = Vec::new();
    collect_text(paragraph, &mut runs);
    runs
}

fn collect_text(element: &Element, runs: &mut Vec<OdtPageText>) {
    for child in &element.children {
        match child {
            Node::Text(text) => runs.push(OdtPageText::Text(text.clone())),
            Node::Element(child) => match child.name.as_str() {
                "page-number" => runs.push(OdtPageText::PageNumber),
                "tab" => runs.push(OdtPageText::Text("\t".into())),
                "line-break" => runs.push(OdtPageText::Text("\n".into())),
                "frame" | "line" => {}
                name if super::inlines::is_left_out(name) => {}
                _ => collect_text(child, runs),
            },
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct OdtLine {
    pub endpoints: [[f64; 2]; 2],
    pub anchor: Option<String>,
}

pub(super) fn lines_of(element: &Element) -> Vec<OdtLine> {
    element
        .descendants("line")
        .into_iter()
        .filter_map(|line| {
            Some(OdtLine {
                endpoints: line_endpoints(line)?,
                anchor: line.attribute("anchor-type").map(str::to_owned),
            })
        })
        .collect()
}

fn line_endpoints(element: &Element) -> Option<[[f64; 2]; 2]> {
    let measure = |name| super::page_geometry::signed_length(element.attribute(name)?);
    Some([
        [measure("x1")?, measure("y1")?],
        [measure("x2")?, measure("y2")?],
    ])
}

#[cfg(test)]
mod tests {
    use crate::model::Block;

    #[test]
    fn preserves_drawn_line_endpoints() {
        let document =
            parsed(r#"<draw:line svg:x1="72pt" svg:y1="-2pt" svg:x2="144pt" svg:y2="36pt"/>"#);
        let line = document.descendants("line")[0];

        assert_eq!(
            super::line_endpoints(line),
            Some([[72.0, -2.0], [144.0, 36.0]])
        );
    }

    #[test]
    fn preserves_page_number_between_footer_runs() {
        let document = parsed(concat!(
            "<text:p>Page <text:span><text:page-number>23</text:page-number></text:span>",
            " of the report</text:p>",
        ));
        let runs = super::page_text(document.descendants("p")[0]);
        assert_eq!(
            runs,
            vec![
                super::OdtPageText::Text("Page ".into()),
                super::OdtPageText::PageNumber,
                super::OdtPageText::Text(" of the report".into()),
            ]
        );
    }

    #[test]
    fn resolves_first_page_resources() {
        let document = parsed(concat!(
            "<style:master-page>",
            "<style:header><text:p>Default header</text:p></style:header>",
            "<style:header-first/>",
            "<style:footer><text:p>Default footer</text:p></style:footer>",
            "<style:footer-first><text:p>First footer</text:p></style:footer-first>",
            "</style:master-page>",
        ));
        let master = document.descendants("master-page")[0];
        assert!(
            super::area(master, "header", true)
                .unwrap()
                .elements()
                .next()
                .is_none()
        );
        let footer = super::area(master, "footer", true).unwrap();
        assert_eq!(footer.child("p").unwrap().text(), "First footer");
        let regular = super::area(master, "header", false).unwrap();
        assert_eq!(regular.child("p").unwrap().text(), "Default header");
    }

    fn parsed(body: &str) -> super::Element {
        let odt = super::super::test_odt::odt(body);
        super::super::super::Package::open(&odt)
            .unwrap()
            .xml("content.xml")
            .unwrap()
    }

    #[test]
    fn preserves_negative_frame_offset() {
        let frame = super::super::super::Package::open(&super::super::test_odt::odt(
            r#"<draw:frame svg:x="3mm" svg:y="-0.2cm"/>"#,
        ))
        .unwrap()
        .xml("content.xml")
        .unwrap();
        assert_eq!(
            super::frame_offset(frame.descendants("frame")[0]),
            [3.0 * 72.0 / 25.4, -2.0 * 72.0 / 25.4]
        );
    }

    #[test]
    fn resolves_header_image_from_styles() {
        let odt = include_bytes!("../../../tests/fixtures/odt/s12-unmarked.odt");
        let page = super::super::read_odt_paged_source(odt)
            .unwrap()
            .master
            .unwrap();

        assert!(page.header.blocks.iter().any(|block| {
            matches!(block, Block::Image { mime, alt, .. }
                if mime == "image/png" && alt == "Synthetic checkerboard logo")
        }));
    }
    #[test]
    fn rejects_external_header_images() {
        use super::super::test_odt::{NAMESPACES, odt_with};

        let png = fixture_logo();
        let href = "https://example.org/logo.png";
        let styles = format!(
            r#"<office:document-styles {NAMESPACES}><office:master-styles>
                <style:master-page style:name="First"><style:header>
                <text:p><draw:frame><draw:image xlink:href="{href}"/></draw:frame></text:p>
                </style:header></style:master-page>
            </office:master-styles></office:document-styles>"#
        );
        let odt = odt_with("", "", &[("styles.xml", styles.as_bytes()), (href, &png)]);

        let source = super::super::read_odt_paged_source(&odt).unwrap();
        let page = source.master.unwrap();

        assert!(
            page.header
                .blocks
                .iter()
                .all(|block| !matches!(block, Block::Image { .. }))
        );
    }
    fn fixture_logo() -> Vec<u8> {
        let odt = include_bytes!("../../../tests/fixtures/odt/s12-unmarked.odt");
        super::super::super::Package::open(odt)
            .unwrap()
            .bytes("Pictures/logo.png")
            .unwrap()
            .unwrap()
    }
}
