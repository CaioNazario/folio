use super::{odt_with, read_odt};
use crate::model::{Face, Typography};
use crate::readers::odt::test_odt::NAMESPACES;

/// A `styles.xml` with `fonts` in `office:font-face-decls` and the `styles`.
fn styles_part(fonts: &str, styles: &str) -> String {
    format!(
        concat!(
            "<office:document-styles {}><office:font-face-decls>{}</office:font-face-decls>",
            "<office:styles>{}</office:styles></office:document-styles>",
        ),
        NAMESPACES, fonts, styles
    )
}

fn typography(fonts: &str, styles: &str) -> Typography {
    let part = styles_part(fonts, styles);
    let bytes = odt_with("<text:p>x</text:p>", "", &[("styles.xml", part.as_bytes())]);
    read_odt(&bytes).unwrap().typography
}

/// A paragraph style `name` with `parent` and the `text-properties`.
fn style(name: &str, parent: Option<&str>, properties: &str) -> String {
    let parent = parent.map_or(String::new(), |p| {
        format!(r#" style:parent-style-name="{p}""#)
    });
    format!(
        r#"<style:style style:name="{name}" style:family="paragraph"{parent}><style:text-properties {properties}/></style:style>"#
    )
}

fn face(size: u16, bold: bool, italic: bool) -> Face {
    Face {
        family: None,
        size: Some(size),
        bold,
        italic,
    }
}

#[test]
fn body_face_comes_from_text_body_then_standard_then_default_style() {
    let default = r#"<style:default-style style:family="paragraph"><style:text-properties fo:font-size="12pt"/></style:default-style>"#;
    let standard = style("Standard", None, r#"fo:font-size="10pt""#);
    let body = style(
        "Text_20_body",
        None,
        r#"fo:font-size="11pt" fo:font-weight="bold""#,
    );

    let with_body = typography("", &(default.to_string() + &standard + &body));
    let with_standard = typography("", &(default.to_string() + &standard));
    let only_default = typography("", default);

    assert_eq!(with_body.body, face(22, true, false));
    assert_eq!(with_standard.body, face(20, false, false));
    assert_eq!(only_default.body, face(24, false, false));
}

#[test]
fn heading_faces_come_from_heading_n_styles() {
    let styles = style(
        "Heading",
        None,
        r#"fo:font-size="14pt" fo:font-style="italic""#,
    ) + &style(
        "Heading_20_1",
        Some("Heading"),
        r#"fo:font-size="18pt" fo:font-weight="bold""#,
    ) + &style("Heading_20_2", Some("Heading"), "");

    let headings = typography("", &styles).headings;

    assert_eq!(headings, [face(36, true, true), face(28, false, true)]);
}

#[test]
fn font_name_resolves_through_font_face_family() {
    let fonts = r#"<style:font-face style:name="Serif1" svg:font-family="'Liberation Serif'"/>"#;
    let styles = style("Text_20_body", None, r#"style:font-name="Serif1""#);

    let family = typography(fonts, &styles).body.family;

    assert_eq!(family.as_deref(), Some("Liberation Serif"));
}

#[test]
fn percentage_font_size_applies_to_the_parent_size() {
    let styles = style("Standard", None, r#"fo:font-size="10pt""#)
        + &style("Text_20_body", Some("Standard"), r#"fo:font-size="120%""#);

    assert_eq!(typography("", &styles).body.size, Some(24));
}

#[test]
fn missing_heading_level_falls_back_to_the_heading_style() {
    let heading = style("Heading", None, r#"fo:font-size="14pt""#);
    let third = style("Heading_20_3", Some("Heading"), r#"fo:font-size="18pt""#);
    let body = style("Text_20_body", None, r#"fo:font-size="11pt""#);

    let with_heading = typography("", &(heading + &third)).headings;
    let without = typography("", &(third.clone() + &body)).headings;

    assert_eq!(
        with_heading,
        [
            face(28, false, false),
            face(28, false, false),
            face(36, false, false)
        ]
    );
    assert_eq!(without[0], face(22, false, false));
}

#[test]
fn missing_heading_level_without_heading_style_uses_the_body_face() {
    let body = style("Text_20_body", None, r#"fo:font-size="11pt""#);
    let third = style("Heading_20_3", None, r#"fo:font-size="18pt""#);

    let headings = typography("", &(body + &third)).headings;

    assert_eq!(headings[1], face(22, false, false));
}
