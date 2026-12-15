use super::*;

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
