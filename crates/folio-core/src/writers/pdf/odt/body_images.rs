//! The pictures of the body in the composed PDF (spec 16).

use super::compose_odt_pdf;
use crate::readers::{ReadError, pdf_glyphs, pdf_images, test_odt::odt_with};
use crate::writers::pdf::test_png::png;

fn frame(attributes: &str) -> String {
    format!(
        r#"<draw:frame {attributes}><draw:image xlink:href="Pictures/a.png"/><svg:desc>Logo</svg:desc></draw:frame>"#
    )
}

fn compose(body: &str, image: &[u8]) -> Vec<u8> {
    compose_odt_pdf(&odt_with(body, "", &[("Pictures/a.png", image)])).unwrap()
}

#[test]
fn composes_body_image_where_it_appears() {
    let body = format!(
        "<text:p>antes</text:p>{}<text:p>depois</text:p>",
        frame(r#"svg:width="3cm" svg:height="1cm""#)
    );

    let pdf = compose(&body, &png(30, 10));

    let images = pdf_images(&pdf);
    let glyphs = pdf_glyphs(&pdf);
    let first = glyphs.iter().find(|glyph| glyph.text == "a").unwrap();
    let last = glyphs.iter().find(|glyph| glyph.text == "d").unwrap();
    assert_eq!(images.len(), 1);
    assert_eq!(
        images[0].after, 5,
        "the image comes after the five glyphs of antes"
    );
    assert!(
        last.y > first.y,
        "depois ({}) is below antes ({})",
        last.y,
        first.y
    );
}

#[test]
fn body_image_takes_the_frame_size() {
    let body = frame(r#"svg:width="3cm" svg:height="1cm""#);

    let images = pdf_images(&compose(&format!("<text:p>x</text:p>{body}"), &png(30, 10)));

    // Measured on the image's bounds in the PDF: 3 cm = 85.04 pt, 1 cm = 28.35 pt.
    assert!((images[0].width - 85.04).abs() < 0.5, "{}", images[0].width);
    assert!(
        (images[0].height - 28.35).abs() < 0.5,
        "{}",
        images[0].height
    );
}

#[test]
fn body_image_is_scaled_to_the_body_width() {
    let body = frame(r#"svg:width="40cm" svg:height="10cm""#);

    let images = pdf_images(&compose(&body, &png(40, 10)));

    // A4 with the 2.5 cm default margins leaves 595.28 - 141.73 = 453.54 pt.
    assert!(
        (images[0].width - 453.54).abs() < 0.5,
        "{}",
        images[0].width
    );
    assert!(
        (images[0].height - 113.39).abs() < 0.5,
        "{}",
        images[0].height
    );
}

#[test]
fn body_image_past_the_pixel_limit_fails_composition() {
    let mut huge = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    huge.extend_from_slice(&40_000u32.to_be_bytes());
    huge.extend_from_slice(&40_000u32.to_be_bytes());
    let odt = odt_with(&frame(""), "", &[("Pictures/a.png", &huge)]);

    let error = compose_odt_pdf(&odt).err();

    assert_eq!(
        error,
        Some(ReadError::Failed("ODT image pixel limit exceeded".into()))
    );
}
