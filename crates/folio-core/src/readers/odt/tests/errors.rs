use super::super::read_odt_paged_source;
use super::*;
use crate::readers::MAX_PACKAGE_NODES;

#[test]
fn truncated_zip_is_read_failed() {
    let bytes = odt("<text:p>a</text:p>");

    assert!(is_read_failed(read_odt(&bytes[..bytes.len() / 2])));
}

#[test]
fn broken_content_xml_is_read_failed() {
    let bytes = odt("<text:p>a</text:span>");

    assert!(is_read_failed(read_odt(&bytes)));
}

#[test]
fn missing_content_xml_is_read_failed() {
    let bytes = zip_of(&[("mimetype", b"application/vnd.oasis.opendocument.text")]);

    assert!(is_read_failed(read_odt(&bytes)));
}

#[test]
fn hundred_thousand_nested_elements_fail_without_overflowing_the_stack() {
    let body = format!("<text:p>{}x</text:p>", "<text:span>".repeat(100_000));

    assert!(is_read_failed(read_odt(&odt(&body))));
}

#[test]
fn package_inflating_past_the_limit_is_read_failed() {
    let zeros = vec![0u8; 1024 * 1024];
    let bomb = odt_with("<text:p>a</text:p>", "", &[("Pictures/zeros.bin", &zeros)]);

    assert!(is_read_failed(read_odt_within(&bomb, 64 * 1024)));
}

#[test]
fn opening_an_odt_with_too_many_elements_is_refused() {
    let filler = "<a/>".repeat(MAX_PACKAGE_NODES);
    let styles = styles_xml(&filler);
    let huge_styles = [("styles.xml", styles.as_bytes())];
    let meta = meta_xml(&filler);
    let huge_meta = [("meta.xml", meta.as_bytes())];
    let books = [
        odt(&filler),
        odt_with("<text:p>a</text:p>", "", &huge_styles),
        odt_with("<text:p>a</text:p>", "", &huge_meta),
    ];

    let errors = books.map(|bytes| {
        let opened = read_odt(&bytes).err();
        (opened, read_odt_paged_source(&bytes).err())
    });

    // The parser's error: `layout_budget`, which only sees a tree already
    // built, says "ODT layout input limit exceeded".
    let refused = Some(ReadError::Failed("too many XML nodes".into()));
    let both = (refused.clone(), refused);
    assert_eq!(errors, [both.clone(), both.clone(), both]);
}
