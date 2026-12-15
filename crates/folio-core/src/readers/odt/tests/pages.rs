use super::{meta_xml, odt_with, read_odt, read_odt_metadata};

const BREAK: &str = r#"<style:style style:name="PB" style:family="paragraph"><style:paragraph-properties fo:break-before="page"/></style:style>"#;

fn chapters(count: usize) -> String {
    let chapter = r#"<text:p text:style-name="PB">Capítulo</text:p>"#;
    format!("<text:p>Capa</text:p>{}", chapter.repeat(count))
}

#[test]
fn without_page_count_pages_are_one_plus_page_breaks() {
    let bytes = odt_with(&chapters(2), BREAK, &[]);

    assert_eq!(read_odt_metadata(&bytes).unwrap().pages, Some(3));
    assert_eq!(read_odt(&bytes).unwrap().metadata.pages, Some(3));
}

#[test]
fn non_numeric_page_count_falls_back_to_counting_breaks() {
    let meta = meta_xml(r#"<meta:document-statistic meta:page-count="muitas"/>"#);
    let bytes = odt_with(&chapters(1), BREAK, &[("meta.xml", meta.as_bytes())]);

    assert_eq!(read_odt_metadata(&bytes).unwrap().pages, Some(2));
}
