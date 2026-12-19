//! ODT packages built in memory for the reader tests.

use super::super::test_docx::zip_of;

/// The namespaces of the OpenDocument parts.
pub const NAMESPACES: &str = concat!(
    r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" "#,
    r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" "#,
    r#"xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" "#,
    r#"xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
    r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
    r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
    r#"xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" "#,
    r#"xmlns:dc="http://purl.org/dc/elements/1.1/" "#,
    r#"xmlns:xlink="http://www.w3.org/1999/xlink""#,
);

/// An ODT whose `office:text` holds `body`.
pub fn odt(body: &str) -> Vec<u8> {
    odt_with(body, "", &[])
}

/// An ODT with `automatic` styles in the `content.xml`.
pub fn odt_styled(automatic: &str, body: &str) -> Vec<u8> {
    odt_with(body, automatic, &[])
}

/// An ODT with `body`, the `automatic` styles and the other `parts`, given
/// as (name, content).
pub fn odt_with(body: &str, automatic: &str, parts: &[(&str, &[u8])]) -> Vec<u8> {
    let content = format!(
        concat!(
            "<office:document-content {}>",
            "<office:automatic-styles>{}</office:automatic-styles>",
            "<office:body><office:text>{}</office:text></office:body>",
            "</office:document-content>",
        ),
        NAMESPACES, automatic, body
    );
    let mimetype = "application/vnd.oasis.opendocument.text";
    let mut all = vec![
        ("mimetype", mimetype.as_bytes()),
        ("content.xml", content.as_bytes()),
    ];
    all.extend_from_slice(parts);
    zip_of(&all)
}

/// An ODT with a readable body whose manifest declares encryption, as a
/// protected one: only the protection rule can refuse it.
pub fn protected_odt() -> Vec<u8> {
    let manifest = concat!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0">"#,
        r#"<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml">"#,
        r#"<manifest:encryption-data manifest:checksum-type="SHA1/1K" manifest:checksum="x"/>"#,
        "</manifest:file-entry></manifest:manifest>",
    );
    let parts = [("META-INF/manifest.xml", manifest.as_bytes())];
    odt_with("<text:p>Texto</text:p>", "", &parts)
}

/// A `styles.xml` part holding the named `styles`.
pub fn styles_xml(styles: &str) -> String {
    format!(
        "<office:document-styles {NAMESPACES}><office:styles>{styles}</office:styles></office:document-styles>"
    )
}

/// A `meta.xml` part holding the `properties` of `office:meta`.
pub fn meta_xml(properties: &str) -> String {
    format!(
        "<office:document-meta {NAMESPACES}><office:meta>{properties}</office:meta></office:document-meta>"
    )
}
