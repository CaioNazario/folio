//! Line spacing of the composed ODT PDF: no line invades its neighbours.

use super::compose_odt_pdf;
use crate::readers::test_odt::{NAMESPACES, odt_styled, odt_with};

const LONG: &str = "Lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor incididunt ut labore et dolore magna aliqua ut enim ad minim veniam quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur excepteur sint occaecat cupidatat non proident sunt in culpa qui officia deserunt mollit anim id est laborum";

/// A paragraph style `P` with the given size, spacing and extra properties.
fn style(name: &str, size: &str, paragraph: &str, bold: bool) -> String {
    let weight = if bold {
        r#" fo:font-weight="bold""#
    } else {
        ""
    };
    format!(
        r#"<style:style style:name="{name}" style:family="paragraph">
        <style:paragraph-properties {paragraph}/>
        <style:text-properties fo:font-size="{size}"{weight}/></style:style>"#
    )
}

/// The distinct baselines (glyph y) of the PDF, sorted ascending.
fn baselines(pdf: &[u8]) -> Vec<f64> {
    let mut ys: Vec<f64> = Vec::new();
    for glyph in crate::readers::pdf_glyphs(pdf) {
        if !ys.iter().any(|y| (y - glyph.y).abs() < 0.5) {
            ys.push(glyph.y);
        }
    }
    ys.sort_by(f64::total_cmp);
    ys
}

/// The distance between the first two baselines.
fn line_distance(pdf: &[u8]) -> f64 {
    let ys = baselines(pdf);
    assert!(ys.len() >= 3, "expected 3 or more lines, got {ys:?}");
    (ys[1] - ys[0]).abs()
}

fn justified(line_height: &str) -> f64 {
    let properties = format!(r#"fo:text-align="justify" fo:line-height="{line_height}""#);
    let styles = style("P", "12pt", &properties, false);
    let body = format!(r#"<text:p text:style-name="P">{LONG}</text:p>"#);
    line_distance(&compose_odt_pdf(&odt_styled(&styles, &body)).unwrap())
}

#[test]
fn wrapped_lines_of_a_paragraph_do_not_overlap() {
    let distance = justified("100%");

    assert!((13.2..=18.0).contains(&distance), "distance was {distance}");
}

#[test]
fn proportional_line_height_follows_the_font_size() {
    let single = justified("100%");
    let one_and_half = justified("150%");

    let ratio = one_and_half / single;
    assert!(
        (1.425..=1.575).contains(&ratio),
        "{single} -> {one_and_half}"
    );
}

#[test]
fn fixed_line_height_is_the_baseline_distance() {
    let distance = justified("0.6cm");

    assert!((distance - 17.0).abs() <= 0.5, "distance was {distance}");
}

/// The first glyph baseline of the given font size (y grows downwards).
fn baseline_of_size(pdf: &[u8], size: f64) -> f64 {
    let glyphs = crate::readers::pdf_glyphs(pdf);
    let glyph = glyphs.iter().find(|glyph| (glyph.size - size).abs() < 0.1);
    glyph.unwrap_or_else(|| panic!("no glyph of size {size}")).y
}

#[test]
fn heading_and_the_next_paragraph_do_not_overlap() {
    let none = r#"fo:margin-top="0cm" fo:margin-bottom="0cm""#;
    let styles = style("H", "16pt", none, true) + &style("P", "12pt", none, false);
    let body =
        r#"<text:p text:style-name="H">Titulo</text:p><text:p text:style-name="P">Texto</text:p>"#;
    let pdf = compose_odt_pdf(&odt_styled(&styles, body)).unwrap();

    let heading = baseline_of_size(&pdf, 16.0);
    let paragraph = baseline_of_size(&pdf, 12.0);
    assert!(paragraph - 0.75 * 12.0 > heading + 0.2 * 16.0);
}

#[test]
fn header_lines_do_not_overlap() {
    let styles = format!(
        r#"<office:document-styles {NAMESPACES}><office:master-styles>
        <style:master-page style:name="Standard"><style:header>
        <text:p>Nome</text:p><text:p>CRP 00/00000</text:p>
        </style:header></style:master-page></office:master-styles></office:document-styles>"#
    );
    let odt = odt_with(
        "<text:p>Corpo</text:p>",
        "",
        &[("styles.xml", styles.as_bytes())],
    );
    let pdf = compose_odt_pdf(&odt).unwrap();

    let size = crate::readers::pdf_glyphs(&pdf)[0].size;
    let lines = baselines(&pdf);
    let (name, crp) = (lines[0], lines[1]);
    assert!(crp - name >= 1.1 * size);
}
