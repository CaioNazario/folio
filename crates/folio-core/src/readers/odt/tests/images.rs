use super::{odt_with, para, read_odt};
use crate::display::IMAGE_LIMIT;
use crate::model::Block;
use crate::size_limit::MAX_DOCUMENT_BYTES;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nresto";

/// A frame anchored in the text holding `inside`.
fn frame(inside: &str) -> String {
    format!(r#"<draw:frame text:anchor-type="as-char">{inside}</draw:frame>"#)
}

fn picture(href: &str) -> String {
    format!(r#"<draw:image xlink:href="{href}"/>"#)
}

fn image(bytes: &[u8], mime: &str, alt: &str) -> Block {
    Block::Image {
        bytes: bytes.to_vec(),
        mime: mime.to_string(),
        alt: alt.to_string(),
    }
}

/// The blocks of `body` in a package holding the `parts`.
fn blocks_with(body: &str, parts: &[(&str, &[u8])]) -> Vec<Block> {
    read_odt(&odt_with(body, "", parts)).unwrap().blocks
}

#[test]
fn frame_image_becomes_image_with_desc_alt() {
    let inside =
        picture("Pictures/a.png") + "<svg:title>Título</svg:title><svg:desc>Gráfico</svg:desc>";
    let body = format!("<text:p>{}</text:p>", frame(&inside));

    let blocks = blocks_with(&body, &[("Pictures/a.png", PNG)]);

    assert_eq!(blocks, [image(PNG, "image/png", "Gráfico")]);
}

#[test]
fn image_alt_falls_back_to_svg_title() {
    let inside = picture("Pictures/a.png") + "<svg:title>Título</svg:title>";
    let body = format!("<text:p>{}</text:p>", frame(&inside));

    let blocks = blocks_with(&body, &[("Pictures/a.png", PNG)]);

    assert_eq!(blocks, [image(PNG, "image/png", "Título")]);
}

#[test]
fn image_in_the_middle_of_a_paragraph_splits_it() {
    let inside = picture("Pictures/a.png") + "<svg:desc>Ponto</svg:desc>";
    let body = format!(
        "<text:p>Antes<text:span>de{}dobra</text:span>Depois</text:p>",
        frame(&inside)
    );

    let blocks = blocks_with(&body, &[("Pictures/a.png", PNG)]);

    let middle = [
        para("Antesde"),
        image(PNG, "image/png", "Ponto"),
        para("dobraDepois"),
    ];
    assert_eq!(blocks, middle);
}

#[test]
fn external_object_and_unsupported_images_are_ignored() {
    let frames = [
        frame(&picture("http://example.com/a.png")),
        frame(&picture("Pictures/missing.png")),
        frame(&picture("Pictures/a.emf")),
        frame(r#"<draw:object xlink:href="./Object 1"/><svg:desc>Fórmula</svg:desc>"#),
        frame("<draw:image><office:binary-data>iVBORw0KGgo=</office:binary-data></draw:image>"),
    ];
    let body = format!("<text:p>Texto{}</text:p>", frames.concat());
    let emf = b"\x01\x00\x00\x00 EMF".as_slice();

    let blocks = blocks_with(&body, &[("Pictures/a.emf", emf)]);

    assert_eq!(blocks, [para("Texto")]);
}

#[test]
fn image_past_the_reader_limit_is_ignored() {
    let mut big = PNG.to_vec();
    big.resize(IMAGE_LIMIT as usize + 1, 0);
    let body = format!("<text:p>{}</text:p>", frame(&picture("Pictures/big.png")));

    let blocks = blocks_with(&body, &[("Pictures/big.png", &big)]);

    assert_eq!(blocks, []);
}

#[test]
fn text_box_blocks_enter_where_the_frame_is() {
    let text_box = "<draw:text-box><text:p>Caixa</text:p><text:list><text:list-item><text:p>Item</text:p></text:list-item></text:list></draw:text-box>";
    let body = format!("<text:p>Antes{}Depois</text:p>", frame(text_box));

    let blocks = blocks_with(&body, &[]);

    let list = Block::List {
        ordered: false,
        items: vec![vec![para("Item")]],
    };
    assert_eq!(blocks, [para("Antes"), para("Caixa"), list, para("Depois")]);
}

#[test]
fn frame_text_never_joins_the_anchor_paragraph() {
    let pieces = [
        "<svg:title>Título</svg:title><svg:desc>Descrição</svg:desc>",
        r#"<draw:image><office:binary-data>iVBORw0KGgo=</office:binary-data></draw:image>"#,
        r#"<draw:object xlink:href="./Object 1"/>"#,
        "<draw:text-box><text:p>Caixa</text:p></draw:text-box>",
    ];
    let body = format!(
        "<text:h>Capítulo{}</text:h><text:p>Âncora{}</text:p>",
        frame(&pieces.concat()),
        frame(&pieces.concat())
    );

    let blocks = blocks_with(&body, &[]);

    let heading = Block::Heading {
        level: 1,
        content: vec![super::text("Capítulo")],
    };
    let expected = [heading, para("Caixa"), para("Âncora"), para("Caixa")];
    assert_eq!(blocks, expected);
}

#[test]
fn images_past_the_document_total_are_ignored() {
    let mut big = PNG.to_vec();
    big.resize(IMAGE_LIMIT as usize, 0);
    let frames = frame(&picture("Pictures/big.png")).repeat(20);
    let body = format!("<text:p>{frames}</text:p>");

    let blocks = blocks_with(&body, &[("Pictures/big.png", &big)]);

    let fitting = (MAX_DOCUMENT_BYTES / IMAGE_LIMIT) as usize;
    assert_eq!(blocks.len(), fitting);
}

#[test]
fn frames_inside_notes_and_comments_are_left_out() {
    let note = format!(
        "<text:note><text:note-body><text:p>{}</text:p></text:note-body></text:note>",
        frame(&picture("Pictures/a.png"))
    );
    let body = format!("<text:p>Antes{note}Depois</text:p>");

    let blocks = blocks_with(&body, &[("Pictures/a.png", PNG)]);

    assert_eq!(blocks, [para("AntesDepois")]);
}

#[test]
fn frame_falls_back_to_its_next_image_when_the_first_is_unsupported() {
    let inside = picture("Pictures/a.svg") + &picture("Pictures/a.png");
    let body = format!("<text:p>{}</text:p>", frame(&inside));
    let unknown = b"not an image".as_slice();

    let blocks = blocks_with(
        &body,
        &[("Pictures/a.svg", unknown), ("Pictures/a.png", PNG)],
    );

    assert_eq!(blocks, [image(PNG, "image/png", "")]);
}

#[test]
fn frame_in_a_heading_follows_the_heading() {
    let inside = picture("Pictures/a.png") + "<svg:desc>Logo</svg:desc>";
    let text_box = "<draw:text-box><text:p>Caixa</text:p></draw:text-box>";
    let body = format!(
        "<text:h>Título{}{}</text:h>",
        frame(&inside),
        frame(text_box)
    );

    let blocks = blocks_with(&body, &[("Pictures/a.png", PNG)]);

    let heading = Block::Heading {
        level: 1,
        content: vec![super::text("Título")],
    };
    assert_eq!(
        blocks,
        [heading, image(PNG, "image/png", "Logo"), para("Caixa")]
    );
}

#[test]
fn frame_in_a_note_beside_another_frame_is_left_out() {
    let note = format!(
        "<text:note><text:note-body><text:p>{}</text:p></text:note-body></text:note>",
        frame(&picture("Pictures/a.png"))
    );
    let own = frame("<draw:text-box><text:p>Caixa</text:p></draw:text-box>");
    let body = format!("<text:p>Antes{own}{note}Depois</text:p>");

    let blocks = blocks_with(&body, &[("Pictures/a.png", PNG)]);

    assert_eq!(blocks, [para("Antes"), para("Caixa"), para("Depois")]);
}
