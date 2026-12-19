//! Text and formatting retained for paginated ODT composition.

use std::sync::Arc;

use super::super::{Element, Node};
use super::inlines::{collapse, is_left_out, space_count};
use super::paragraph_style::{ParagraphStyle, properties};
use super::styles::{FontSize, Style, Styles};

#[derive(Debug, PartialEq)]
pub struct VisualParagraph {
    pub runs: Vec<VisualRun>,
    pub properties: ParagraphStyle,
    pub page_breaks: (bool, bool),
}

#[cfg(test)]
impl VisualParagraph {
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }
}

#[derive(Debug, PartialEq)]
pub struct VisualRun {
    pub content: VisualContent,
    pub face: Arc<VisualFace>,
    pub link: Option<Arc<str>>,
}

#[derive(Debug, PartialEq)]
pub enum VisualContent {
    Text(String),
    Spaces(usize),
    LineBreak,
    Tab,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisualFace {
    pub bold: bool,
    pub italic: bool,
    pub size: Option<f32>,
    pub family: Option<Arc<str>>,
    pub color: Option<[u8; 3]>,
    pub background: Option<[u8; 3]>,
    pub underline: bool,
    pub strike: bool,
    pub position: Option<Arc<str>>,
}

#[derive(Debug, Default)]
pub(super) struct FaceProperties {
    family: Option<Arc<str>>,
    color: Option<Arc<str>>,
    background: Option<Arc<str>>,
    underline: Option<bool>,
    strike: Option<bool>,
    position: Option<Arc<str>>,
}

impl FaceProperties {
    pub(super) fn of(properties: Option<&Element>) -> Self {
        let attr = |name| properties.and_then(|element| element.attribute(name));
        Self {
            family: attr("font-family").map(|name| Arc::from(name.trim_matches(['\'', '"']))),
            color: attr("color").map(Arc::from),
            background: attr("background-color").map(Arc::from),
            underline: attr("text-underline-style").map(|value| value != "none"),
            strike: attr("text-line-through-style").map(|value| value != "none"),
            position: attr("text-position").map(Arc::from),
        }
    }
}

impl VisualFace {
    fn apply(&mut self, styles: &Styles, style: &Style) {
        let extra = &style.visual_face;
        let family = style
            .font_name
            .as_deref()
            .map(|name| Arc::from(styles.font_family(name).unwrap_or(name)));
        self.family = family
            .or_else(|| extra.family.clone())
            .or(self.family.take());
        self.size = size(self.size, style.font_size);
        self.bold = style.bold.unwrap_or(self.bold);
        self.italic = style.italic.unwrap_or(self.italic);
        self.underline = extra.underline.unwrap_or(self.underline);
        self.strike = extra.strike.unwrap_or(self.strike);
        self.position = extra.position.clone().or(self.position.take());
        self.color = color(self.color, extra.color.as_deref());
        self.background = color(self.background, extra.background.as_deref());
    }
}

fn size(parent: Option<f32>, specified: Option<FontSize>) -> Option<f32> {
    let points = match specified {
        Some(FontSize::Points(points)) => points,
        Some(FontSize::Percent(percent)) => parent.unwrap_or(11.0) * percent / 100.0,
        None => return parent,
    };
    Some(points)
        .filter(|points| points.is_finite() && *points > 0.0)
        .or(parent)
}

fn color(parent: Option<[u8; 3]>, specified: Option<&str>) -> Option<[u8; 3]> {
    if matches!(specified, Some("transparent" | "auto")) {
        return None;
    }
    let parsed = specified
        .and_then(|value| value.strip_prefix('#'))
        .filter(|hex| hex.len() == 6)
        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
        .map(|rgb| {
            let [_, red, green, blue] = rgb.to_be_bytes();
            [red, green, blue]
        });
    parsed.or(parent)
}

pub(super) fn visual_paragraph(paragraph: &Element, styles: &Styles) -> VisualParagraph {
    let chain = styles.chain(paragraph.attribute("style-name"));
    VisualParagraph {
        runs: runs_of(paragraph, styles, &chain),
        properties: properties(&chain),
        page_breaks: styles.page_breaks(paragraph.attribute("style-name")),
    }
}

fn runs_of(paragraph: &Element, styles: &Styles, chain: &[&Style]) -> Vec<VisualRun> {
    let mut face = VisualFace::default();
    for style in chain.iter().rev() {
        face.apply(styles, style);
    }
    let mut cursor = VisualCursor {
        styles,
        spaced: true,
        runs: Vec::new(),
    };
    cursor.walk(paragraph, &Arc::new(face), None);
    cursor.runs
}

struct VisualCursor<'a> {
    styles: &'a Styles,
    spaced: bool,
    runs: Vec<VisualRun>,
}

impl VisualCursor<'_> {
    fn walk(&mut self, parent: &Element, face: &Arc<VisualFace>, link: Option<&Arc<str>>) {
        for node in &parent.children {
            match node {
                Node::Text(text) => self.text(text, face, link),
                Node::Element(child) => self.element(child, face, link),
            }
        }
    }

    fn text(&mut self, text: &str, face: &Arc<VisualFace>, link: Option<&Arc<str>>) {
        let collapsed = collapse(text, &mut self.spaced);
        if !collapsed.is_empty() {
            self.push(VisualContent::Text(collapsed), face, link);
        }
    }

    fn element(&mut self, child: &Element, face: &Arc<VisualFace>, link: Option<&Arc<str>>) {
        match child.name.as_str() {
            name if is_left_out(name) || name == "frame" => {}
            "span" => self.span(child, face, link),
            "a" => {
                let target = child.attribute("href").map(Arc::from);
                self.walk(child, face, target.as_ref().or(link));
            }
            "s" => self.spacing(VisualContent::Spaces(space_count(child)), face, link),
            "tab" => self.spacing(VisualContent::Tab, face, link),
            "line-break" => self.push(VisualContent::LineBreak, face, link),
            _ => self.walk(child, face, link),
        }
    }

    fn spacing(&mut self, content: VisualContent, face: &Arc<VisualFace>, link: Option<&Arc<str>>) {
        self.spaced = false;
        self.push(content, face, link);
    }

    fn span(&mut self, child: &Element, outer: &Arc<VisualFace>, link: Option<&Arc<str>>) {
        let chain = self.styles.named_chain(child.attribute("style-name"));
        if chain.is_empty() {
            return self.walk(child, outer, link);
        }
        let mut face = (**outer).clone();
        for style in chain.into_iter().rev() {
            face.apply(self.styles, style);
        }
        self.walk(child, &Arc::new(face), link);
    }

    fn push(&mut self, content: VisualContent, face: &Arc<VisualFace>, link: Option<&Arc<str>>) {
        self.runs.push(VisualRun {
            content,
            face: face.clone(),
            link: link.cloned(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readers::parse_with_entities;

    const STYLED_TEXT: &str = r##"<document>
          <automatic-styles>
            <style name="Paragraph"><text-properties font-weight="bold" font-style="italic" font-size="12pt" font-family="Libertinus Serif" color="#123456" background-color="#abcdef" text-underline-style="solid" text-line-through-style="solid" text-position="super 58%"/></style>
            <style name="Span"><text-properties font-style="normal" font-size="150%"/></style>
          </automatic-styles>
          <p style-name="Paragraph"><span style-name="Span">text</span></p>
        </document>"##;

    #[test]
    fn inherits_unset_span_properties() {
        let document = parse_with_entities(STYLED_TEXT, |_| None).unwrap();
        let styles = Styles::of(&document, None);

        let runs = visual_paragraph(document.child("p").unwrap(), &styles).runs;
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].content, VisualContent::Text("text".into()));
        assert!(runs[0].face.bold);
        assert!(!runs[0].face.italic);
        assert_eq!(runs[0].face.size, Some(18.0));
        assert_eq!(runs[0].face.family.as_deref(), Some("Libertinus Serif"));
        assert_eq!(runs[0].face.color, Some([0x12, 0x34, 0x56]));
        assert_eq!(runs[0].face.background, Some([0xab, 0xcd, 0xef]));
        assert!(runs[0].face.underline);
        assert!(runs[0].face.strike);
        assert_eq!(runs[0].face.position.as_deref(), Some("super 58%"));
    }

    #[test]
    fn preserves_visual_empty_paragraphs() {
        use crate::readers::{read_odt_paged_source, test_odt::odt};

        let bytes = odt("<text:p>Before</text:p><text:p/><text:p>After</text:p>");
        let source = read_odt_paged_source(&bytes).unwrap();

        assert_eq!(source.blocks.len(), 3);
        assert!(source.blocks[1].paragraph().is_empty());
        assert_eq!(source.model.blocks.len(), 2);
    }

    const TABBED_PARAGRAPH: &str = r#"
      <style:style style:name="Base">
        <style:paragraph-properties style:tab-stop-distance="36pt">
          <style:tab-stops>
            <style:tab-stop style:position="2in" style:type="right"/>
            <style:tab-stop style:position="1in" style:type="char" style:char="," style:leader-text="."/>
          </style:tab-stops>
        </style:paragraph-properties>
      </style:style>
      <style:style style:name="Child" style:parent-style-name="Base">
        <style:paragraph-properties fo:text-align="center" fo:line-height="125%" fo:margin-top="6pt" fo:margin-bottom="3pt"/>
      </style:style>"#;

    #[test]
    fn resolves_paragraph_tab_stops() {
        use crate::readers::{read_odt_paged_source, test_odt::odt_styled};

        let odt = odt_styled(
            TABBED_PARAGRAPH,
            r#"<text:p text:style-name="Child">Left<text:tab/>Right</text:p>"#,
        );
        let source = read_odt_paged_source(&odt).unwrap();
        let paragraph = source.blocks[0].paragraph();

        assert_paragraph_style(&paragraph.properties);
        assert_eq!(paragraph.runs[1].content, VisualContent::Tab);
    }

    fn assert_paragraph_style(properties: &ParagraphStyle) {
        use super::super::paragraph_style::{ParagraphAlignment, ParagraphLength};

        let points = |size| Some(ParagraphLength::Points(size));
        assert_eq!(properties.alignment, Some(ParagraphAlignment::Center));
        assert_eq!(properties.line_height, Some(ParagraphLength::Ratio(1.25)));
        assert_eq!(properties.spacing, [points(6.0), points(3.0)]);
        assert_eq!(properties.tab_distance, Some(36.0));
        assert_tab_stops(&properties.tab_stops);
    }

    fn assert_tab_stops(stops: &[super::super::paragraph_style::TabStop]) {
        use super::super::paragraph_style::{TabAlignment, TabStop};

        let stop = |position, alignment, leader| TabStop {
            position,
            alignment,
            leader,
        };
        assert_eq!(
            stops,
            [
                stop(72.0, TabAlignment::Character(','), Some('.')),
                stop(144.0, TabAlignment::Right, None),
            ]
        );
    }
}
