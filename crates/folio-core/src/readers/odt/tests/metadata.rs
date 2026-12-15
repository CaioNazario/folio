use super::*;

#[test]
fn page_count_comes_from_document_statistic() {
    let meta = meta_xml(r#"<meta:document-statistic meta:page-count="7"/>"#);
    let bytes = odt_with("", "", &[("meta.xml", meta.as_bytes())]);

    assert_eq!(read_odt_metadata(&bytes).unwrap(), pages(7));
}

#[test]
fn odt_without_meta_xml_has_only_pages() {
    assert_eq!(
        read_odt_metadata(&odt("<text:p>a</text:p>")).unwrap(),
        pages(1)
    );
}
