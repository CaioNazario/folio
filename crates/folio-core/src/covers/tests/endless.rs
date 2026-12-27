//! Pages whose drawing never ends, and images the drawing never reaches.

use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use super::codecs;
use super::*;
use crate::covers::{pdf, pdf_images};

/// A budget spent in seconds by a test build, and ten times what an ordinary
/// page here takes.
const TEST_BUDGET: u32 = 20_000;

/// Far above what giving up takes in a test build, and far below forever.
const PATIENCE: Duration = Duration::from_secs(120);

/// Whether `pdf` gives a cover, drawn in a thread of its own so that a page
/// that never ends fails the test instead of hanging it.
fn drawing(pdf: Vec<u8>) -> Receiver<bool> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || send.send(pdf::cover_within(pdf, TEST_BUDGET).is_some()));
    receive
}

/// A page with `resources` of what `add` writes, showing `content`.
fn page(content: &str, add: impl FnOnce(&mut Writer) -> String) -> Vec<u8> {
    let mut writer = Writer::default();
    let resources = add(&mut writer);
    writer.document(&[content.as_bytes().to_vec()], &resources, "<< >>");
    writer.finish()
}

/// A form without `/Resources` of its own: it uses those of who shows it,
/// which is how it can reach itself. A form that names itself in its own is
/// refused by the parser.
fn form(writer: &mut Writer, extra: &str, content: &str) -> usize {
    let dict = format!("/Type /XObject /Subtype /Form /BBox [0 0 612 792] {extra}");
    writer.stream(&dict, content.as_bytes())
}

/// An empty form that shows itself twice: 2⁵⁰ forms within the depth limit.
fn form_calling_itself() -> Vec<u8> {
    page("/Im Do", |writer| {
        let own = form(writer, "", "/Im Do /Im Do");
        format!("/XObject << /Im {own} 0 R >>")
    })
}

/// A soft mask that applies itself twice, each time under another matrix.
fn mask_applying_itself() -> Vec<u8> {
    page("/G gs 0 0 612 792 re f", |writer| {
        let group = "/Group << /S /Transparency /CS /DeviceGray >>";
        let content = "q 0.9 0 0 0.9 0 0 cm /G gs 0 0 612 792 re f Q q 0.9 0 0 0.9 1 0 cm /G gs 0 0 612 792 re f Q";
        let own = form(writer, group, content);
        format!("/ExtGState << /G << /SMask << /S /Luminosity /G {own} 0 R >> >> >>")
    })
}

/// The form that calls itself, also showing an image whose size takes work to
/// read: behind Flate, with much data after its header.
fn form_calling_itself_around_an_image() -> Vec<u8> {
    page("/Im Do", |writer| {
        let mut data = codecs::jpx((100, 100));
        data.resize(60_000, 0);
        let image = writer.stream(
            "/Type /XObject /Subtype /Image /Width 100 /Height 100 /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter [/FlateDecode /JPXDecode]",
            &codecs::zlib(&data),
        );
        let own = form(writer, "", "/Im Do /J Do /Im Do");
        format!("/XObject << /Im {own} 0 R /J {image} 0 R >>")
    })
}

/// The form that calls itself, also writing many glyphs: far more work per
/// call than an empty one.
fn form_calling_itself_around_text() -> Vec<u8> {
    page("/Im Do", |writer| {
        let text = format!(
            "BT /F1 4 Tf 10 10 Td ({}) Tj ET /Im Do /Im Do",
            "a".repeat(2_000)
        );
        let own = form(writer, "", &text);
        format!("/XObject << /Im {own} 0 R >>")
    })
}

/// An ordinary form, shown many times over.
fn repeated_form() -> Vec<u8> {
    let content = "/Im Do ".repeat(1_000);
    page(&content, |writer| {
        let square = form(writer, "", "1 0 0 rg 0 0 612 792 re f");
        format!("/XObject << /Im {square} 0 R >>")
    })
}

/// What each page that never ends gave; `None` for one still being drawn.
fn endless_covers() -> [(&'static str, Option<bool>); 4] {
    let endless = [
        ("form", form_calling_itself()),
        ("mask", mask_applying_itself()),
        ("image", form_calling_itself_around_an_image()),
        ("text", form_calling_itself_around_text()),
    ]
    .map(|(name, pdf)| (name, drawing(pdf)));
    // One deadline for all of them: they are drawn at the same time.
    let deadline = Instant::now() + PATIENCE;
    endless.map(|(name, cover)| {
        let left = deadline.saturating_duration_since(Instant::now());
        (name, cover.recv_timeout(left).ok())
    })
}

#[test]
fn a_pdf_page_that_never_ends_has_no_cover() {
    assert_eq!(pdf_images::BUDGET, 1_000_000, "what the app draws with");
    let covers = endless_covers();

    let none = Some(false);
    assert_eq!(
        covers,
        [
            ("form", none),
            ("mask", none),
            ("image", none),
            ("text", none)
        ]
    );
    assert_eq!(drawing(repeated_form()).recv_timeout(PATIENCE), Ok(true));
}

/// A page showing an image just above the pixel limit, its lower left corner
/// at (`x`, `y`).
fn huge_image_at(x: i32, y: i32) -> Vec<u8> {
    let content = format!("q 100 0 0 100 {x} {y} cm /Im Do Q");
    page(&content, |writer| {
        let image = writer.stream(
            "/Type /XObject /Subtype /Image /Width 10001 /Height 10000 /ColorSpace /DeviceGray /BitsPerComponent 8",
            b"x",
        );
        format!("/XObject << /Im {image} 0 R >>")
    })
}

#[test]
fn a_huge_image_outside_the_page_does_not_take_the_cover() {
    let drawn = |(x, y)| cover(Format::Pdf, &huge_image_at(x, y)).is_some();
    // Right of, above, left of and below the 612 × 792 page.
    let outside = [(700, 100), (100, 900), (-200, 100), (100, -200)];
    // Reaching into it over each of those edges.
    let touching = [(600, 100), (100, 780), (-90, 100), (100, -90)];

    assert_eq!(outside.map(drawn), [true; 4]);
    assert_eq!(touching.map(drawn), [false; 4]);
}
