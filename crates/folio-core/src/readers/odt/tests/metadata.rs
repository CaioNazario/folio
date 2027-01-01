use super::page_breaks::BEFORE;
use super::*;
use crate::readers::MAX_PACKAGE_NODES;
use crate::readers::odt::test_odt::styles_xml;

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

#[test]
fn an_odt_with_too_many_elements_keeps_its_properties() {
    let meta = meta_xml("<dc:title>Ata</dc:title>");
    let meta = ("meta.xml", meta.as_bytes());
    let body = r#"<text:p>um</text:p><text:p text:style-name="PB">dois</text:p>"#;
    let filler = |count| "<a/>".repeat(count);
    // The rest of each part takes far fewer than the 100 nodes left.
    let below = body.to_string() + &filler(MAX_PACKAGE_NODES - 100);
    let past = body.to_string() + &filler(MAX_PACKAGE_NODES);
    let styles = styles_xml(&filler(MAX_PACKAGE_NODES));
    let books = [
        odt_with(&below, BEFORE, &[meta]),
        odt_with(&past, BEFORE, &[meta]),
        odt_with(body, BEFORE, &[meta, ("styles.xml", styles.as_bytes())]),
    ];

    let read = books.map(|bytes| {
        let metadata = read_odt_metadata(&bytes).unwrap();
        (metadata.title, metadata.pages)
    });

    let ata = |pages| (Some("Ata".to_string()), Some(pages));
    assert_eq!(read, [ata(2), ata(1), ata(1)]);
}

#[test]
fn an_odt_whose_text_expands_past_the_limit_keeps_its_properties() {
    let meta = meta_xml("<dc:title>Ata</dc:title>");
    let meta = ("meta.xml", meta.as_bytes());
    let body = r#"<text:p>um</text:p><text:p text:style-name="PB">dois</text:p>"#;
    // Each `text:s` stands for 1000 bytes of the 32 MiB the count takes.
    let spaced = |count| {
        let spaces = r#"<text:s text:c="1000"/>"#.repeat(count);
        odt_with(&format!("{body}<text:p>{spaces}</text:p>"), BEFORE, &[meta])
    };

    let read = [spaced(33_000), spaced(34_000)].map(|bytes| {
        let metadata = read_odt_metadata(&bytes).unwrap();
        (metadata.title, metadata.pages)
    });

    let ata = |pages| (Some("Ata".to_string()), Some(pages));
    assert_eq!(read, [ata(2), ata(1)]);
}

#[test]
fn an_odt_whose_parts_add_up_past_the_limit_keeps_its_properties() {
    let body = r#"<text:p>um</text:p><text:p text:style-name="PB">dois</text:p>"#;
    // Each part stays under its own node limit.
    let filler = "<a/>".repeat(600_000);
    let styles = styles_xml(&filler);
    let parts = [("styles.xml", styles.as_bytes())];
    let bytes = odt_with(&format!("{body}{filler}"), BEFORE, &parts);

    assert_eq!(read_odt_metadata(&bytes).unwrap().pages, Some(1));
}

#[test]
fn an_odt_with_too_many_styles_keeps_its_properties() {
    let meta = meta_xml("<dc:title>Ata</dc:title>");
    let meta = ("meta.xml", meta.as_bytes());
    let body = r#"<text:p>um</text:p><text:p text:style-name="PB">dois</text:p>"#;
    let filler = |count| r#"<style:style style:name="s"/>"#.repeat(count);
    // `PB` is one of the 50,000 styles the count takes.
    let at = BEFORE.to_string() + &filler(49_999);
    let past = BEFORE.to_string() + &filler(50_000);
    let named = styles_xml(&filler(50_000));
    let books = [
        odt_with(body, &at, &[meta]),
        odt_with(body, &past, &[meta]),
        odt_with(body, BEFORE, &[meta, ("styles.xml", named.as_bytes())]),
    ];

    let read = books.map(|bytes| {
        let metadata = read_odt_metadata(&bytes).unwrap();
        (metadata.title, metadata.pages)
    });

    let ata = |pages| (Some("Ata".to_string()), Some(pages));
    assert_eq!(read, [ata(2), ata(1), ata(1)]);
}
