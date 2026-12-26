//! The fields Folio itself keeps in the `extra` of the cached metadata
//! (spec 17): their keys start with `folio:` and the UI does not show them.

use serde_json::{Map, Value};

use crate::model::{Block, Metadata};
use crate::readers::{inline_text, read_md};

/// The prefix of Folio's own keys: a file cannot set them.
const OWN_PREFIX: &str = "folio:";

/// The text of the first level two heading of a Markdown file.
const SECTION_KEY: &str = "folio:section";

/// Present, and true, when the page total was counted from the page breaks.
const PAGES_ESTIMATED_KEY: &str = "folio:pagesEstimated";

/// `metadata` marked when its page total is `estimated`.
pub fn paged_metadata((mut metadata, estimated): (Metadata, bool)) -> Metadata {
    if estimated {
        metadata
            .extra
            .insert(PAGES_ESTIMATED_KEY.to_string(), true.into());
    }
    metadata
}

/// Whether the page total of `metadata` was counted from the page breaks.
pub fn has_estimated_pages(metadata: &Metadata) -> bool {
    metadata.extra.contains_key(PAGES_ESTIMATED_KEY)
}

/// The metadata of a Markdown file, with the text of its section.
pub fn md_metadata(bytes: &[u8]) -> Metadata {
    let model = read_md(bytes);
    let mut metadata = model.metadata;
    metadata.extra.retain(|key, _| !key.starts_with(OWN_PREFIX));
    if let Some(section) = section_of(&model.blocks) {
        metadata
            .extra
            .insert(SECTION_KEY.to_string(), section.into());
    }
    metadata
}

/// The section [`md_metadata`] kept in `extra`.
pub fn section(extra: &Map<String, Value>) -> Option<String> {
    extra.get(SECTION_KEY)?.as_str().map(str::to_string)
}

fn section_of(blocks: &[Block]) -> Option<String> {
    let heading = blocks.iter().find_map(|block| match block {
        Block::Heading { level: 2, content } => Some(content),
        _ => None,
    })?;
    Some(inline_text(heading).trim().to_string()).filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::documents::test_docs::write_doc;
    use crate::readers::test_docx::{app, docx_with};
    use crate::readers::test_odt::{meta_xml, odt_with};
    use crate::workspace::test_env::TestEnv;

    /// The metadata of a document of `content` at `name`, the same on the first
    /// read, which extracts it, and on the second, which is the cached one.
    fn read_twice(name: &str, content: &[u8]) -> Metadata {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let path = write_doc(&workspace, name, content);
        let doc = workspace.index_file(&path).unwrap().unwrap().id;
        let first = workspace.document_metadata(doc).unwrap().unwrap();
        let cached = workspace.document_metadata(doc).unwrap().unwrap();
        assert_eq!(cached, first);
        first
    }

    /// The whole `extra` of [`read_twice`].
    fn extra_of(name: &str, content: &[u8]) -> Value {
        Value::Object(read_twice(name, content).extra)
    }

    /// The page total and the `extra` of [`read_twice`].
    fn pages_and_extra(name: &str, content: &[u8]) -> (Option<u32>, Value) {
        let metadata = read_twice(name, content);
        (metadata.pages, Value::Object(metadata.extra))
    }

    const TWO_PAGES_BY_BREAKS: &str = r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#;

    #[test]
    fn md_section_is_the_first_level_two_heading() {
        let markdown =
            "# Um\n\n```\n## Código\n```\n\n  O *método* de `coleta`  \n---\n\n## Depois\n";

        let extra = extra_of("Tese.md", markdown.as_bytes());

        assert_eq!(extra, json!({"folio:section": "O método de coleta"}));
    }

    #[test]
    fn md_without_level_two_heading_has_no_section() {
        let front = "---\ncurso: SI\n---\n\n";
        let without = format!("{front}# Um\n\n```\n## Código\n```\n\n### Três\n");
        let empty = format!("{front}##\n\n## Depois\n");

        let extras = [without, empty].map(|markdown| extra_of("Tese.md", markdown.as_bytes()));

        assert_eq!(extras, [json!({"curso": "SI"}), json!({"curso": "SI"})]);
    }

    #[test]
    fn docx_with_a_stored_page_total_is_not_estimated() {
        let app = app("<Pages>36</Pages>");
        let docx = docx_with(TWO_PAGES_BY_BREAKS, &[("docProps/app.xml", app.as_bytes())]);

        let read = pages_and_extra("Contrato.docx", &docx);

        assert_eq!(read, (Some(36), json!({})));
    }

    #[test]
    fn docx_without_a_stored_page_total_is_marked_as_estimated() {
        let docx = docx_with(TWO_PAGES_BY_BREAKS, &[]);

        let read = pages_and_extra("Contrato.docx", &docx);

        assert_eq!(read, (Some(2), json!({"folio:pagesEstimated": true})));
    }

    #[test]
    fn odt_page_total_is_marked_the_same_way() {
        let body = r#"<text:p>Capa</text:p><text:p text:style-name="PB">Fim</text:p>"#;
        let style = r#"<style:style style:name="PB" style:family="paragraph"><style:paragraph-properties fo:break-before="page"/></style:style>"#;
        let meta = meta_xml(r#"<meta:document-statistic meta:page-count="7"/>"#);
        let stored = odt_with(body, style, &[("meta.xml", meta.as_bytes())]);
        let counted = odt_with(body, style, &[]);

        let read = [stored, counted].map(|odt| pages_and_extra("Carta.odt", &odt));

        let estimated = json!({"folio:pagesEstimated": true});
        assert_eq!(read, [(Some(7), json!({})), (Some(2), estimated)]);
    }

    #[test]
    fn cached_docx_without_the_mark_is_read_again() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let path = write_doc(
            &workspace,
            "Contrato.docx",
            &docx_with(TWO_PAGES_BY_BREAKS, &[]),
        );
        let doc = workspace.index_file(&path).unwrap().unwrap().id;
        workspace.document_metadata(doc).unwrap();
        // As stored by the extraction before the mark, with a page total the file
        // does not give: only reading the file again brings back the 2.
        let sql = r#"UPDATE document_metadata SET pages = 99, extra = '{"folio:extraction":1}'"#;
        assert_eq!(workspace.conn().execute(sql, []).unwrap(), 1);

        let metadata = workspace.document_metadata(doc).unwrap().unwrap();

        assert_eq!(
            (metadata.pages, Value::Object(metadata.extra)),
            (Some(2), json!({"folio:pagesEstimated": true}))
        );
    }

    #[test]
    fn front_matter_cannot_set_a_folio_key() {
        let markdown =
            b"---\nfolio:section: Falsa\nfolio:extraction: 9\ncurso: SI\n---\n\n# Um\n\nCorpo\n";

        let extra = extra_of("Tese.md", markdown);

        assert_eq!(extra, json!({"curso": "SI"}));
    }

    #[test]
    fn a_stored_total_of_zero_pages_is_counted_and_marked() {
        let app = app("<Pages>0</Pages>");
        let docx = docx_with(TWO_PAGES_BY_BREAKS, &[("docProps/app.xml", app.as_bytes())]);
        let meta = meta_xml(r#"<meta:document-statistic meta:page-count="0"/>"#);
        let odt = odt_with(
            "<text:p>Capa</text:p>",
            "",
            &[("meta.xml", meta.as_bytes())],
        );

        let read = [
            pages_and_extra("Contrato.docx", &docx),
            pages_and_extra("Carta.odt", &odt),
        ];

        let estimated = json!({"folio:pagesEstimated": true});
        assert_eq!(read, [(Some(2), estimated.clone()), (Some(1), estimated)]);
    }
}
