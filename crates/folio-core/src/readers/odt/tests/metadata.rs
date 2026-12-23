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
        Metadata {
            pages_estimated: Some(true),
            ..pages(1)
        }
    );
}

#[test]
fn metadata_keeps_its_properties_when_the_body_cannot_be_read() {
    let meta = meta_xml("<dc:title>Relatório</dc:title>");
    let big = r#"<table:table-row table:number-rows-repeated="1000001"><table:table-cell><text:p>x</text:p></table:table-cell></table:table-row>"#;
    let bytes = odt_with(
        &format!("<table:table>{big}</table:table>"),
        "",
        &[("meta.xml", meta.as_bytes())],
    );

    let metadata = read_odt_metadata(&bytes).unwrap();

    assert_eq!(metadata.title.as_deref(), Some("Relatório"));
    assert_eq!(metadata.pages, Some(1));
}
