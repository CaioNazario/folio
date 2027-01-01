//! The metadata of a DOCX (spec 07, "Metadados"): `docProps/core.xml`, and
//! the pages Word saved in `docProps/app.xml` or, without them, counted from
//! the explicit page breaks.

use jiff::Timestamp;
use serde_json::{Map, Value};

use super::break_count::count_page_breaks;
use super::inlines::is_page_break;
use super::package::Package;
use super::xml::Element;
use super::xml::MAX_PACKAGE_NODES;
use crate::model::Metadata;
use crate::readers::ReadError;
use crate::readers::keywords::split_keywords;

/// The metadata of a DOCX file, without building its document model.
pub fn read_docx_metadata(bytes: &[u8]) -> Result<Metadata, ReadError> {
    Ok(read_docx_paged_metadata(bytes)?.0)
}

/// [`read_docx_metadata`], and whether the page total was counted from the
/// page breaks instead of read from the file.
pub fn read_docx_paged_metadata(bytes: &[u8]) -> Result<(Metadata, bool), ReadError> {
    read_docx_paged_metadata_within(bytes, MAX_PACKAGE_NODES)
}

/// [`read_docx_paged_metadata`], reading no part as a tree past `max_nodes`.
fn read_docx_paged_metadata_within(
    bytes: &[u8],
    max_nodes: usize,
) -> Result<(Metadata, bool), ReadError> {
    let mut package = Package::open(bytes)?;
    // Read even when `app.xml` gives the pages: a broken body still fails.
    let breaks = count_page_breaks(package.stream("word/document.xml")?, max_nodes)?;
    metadata_of(&mut package, breaks.saturating_add(1), max_nodes)
}

/// The metadata of an open `package` whose page breaks make `counted` pages,
/// reading its properties past no more than `max_nodes`. The flag is the one
/// of [`read_docx_paged_metadata`].
pub fn metadata_of(
    package: &mut Package,
    counted: u32,
    max_nodes: usize,
) -> Result<(Metadata, bool), ReadError> {
    // One tree at a time: each is dropped at the end of its statement.
    let metadata = package
        .optional_xml_within("docProps/core.xml", max_nodes)?
        .as_ref()
        .map(core_metadata)
        .unwrap_or_default();
    let saved = package
        .optional_xml_within("docProps/app.xml", max_nodes)?
        .as_ref()
        .and_then(saved_pages);
    let pages = saved.unwrap_or(counted);
    let metadata = Metadata {
        pages: Some(pages),
        ..metadata
    };
    Ok((metadata, saved.is_none()))
}

/// The pages Word counted at its last save (`<Pages>` in `app.xml`);
/// `None` when missing, not a number or zero, which no document has.
fn saved_pages(app: &Element) -> Option<u32> {
    let pages = app.child("Pages")?.text().trim().parse().ok();
    pages.filter(|pages| *pages > 0)
}

/// Approximate pages, without Word's count: one, plus one per explicit
/// page break (a DOCX from Google Docs has no `app.xml`).
pub fn pages_of(document: &Element) -> u32 {
    let breaks = document
        .descendants("br")
        .into_iter()
        .filter(|br| is_page_break(br));
    let breaks = u32::try_from(breaks.count()).unwrap_or(u32::MAX);
    breaks.saturating_add(1)
}

/// The properties of `cp:coreProperties`, by local name.
/// The metadata in `docProps/core.xml`, shared by the Office packages (DOCX,
/// and XLSX in spec 12).
pub fn core_metadata(core: &Element) -> Metadata {
    let property = |name: &str| property(core, name);
    Metadata {
        title: property("title"),
        author: property("creator"),
        subject: property("subject"),
        keywords: split_keywords(property("keywords")),
        created_at: property("created").and_then(|text| millis(&text)),
        modified_at: property("modified").and_then(|text| millis(&text)),
        extra: extra(core),
        ..Metadata::default()
    }
}

/// The trimmed text of the property `name`; `None` when missing or blank.
fn property(core: &Element, name: &str) -> Option<String> {
    let text = core.child(name)?.text();
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// A W3CDTF instant (`2026-11-15T10:00:00Z`) in ms UTC.
fn millis(text: &str) -> Option<i64> {
    let instant = text.parse::<Timestamp>().ok()?;
    Some(instant.as_millisecond())
}

/// The properties the model has no field for, by the name Properties
/// shows: `dc:description` is what Word calls comments.
fn extra(core: &Element) -> Map<String, Value> {
    let fields = [
        ("comments", "description"),
        ("revision", "revision"),
        ("language", "language"),
    ];
    fields
        .into_iter()
        .filter_map(|(key, name)| Some((key.to_string(), Value::String(property(core, name)?))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::test_docx::{app, core, docx, docx_with, zip_of};
    use super::*;

    /// The metadata of an empty document with `core.xml` holding
    /// `properties`.
    fn metadata(properties: &str) -> Metadata {
        let core = core(properties);
        read_docx_metadata(&docx_with("", &[("docProps/core.xml", core.as_bytes())])).unwrap()
    }

    #[test]
    fn docx_metadata_reads_title_author_subject() {
        let properties =
            "<dc:title>Tese</dc:title><dc:creator>Ana</dc:creator><dc:subject>Física</dc:subject>";

        let metadata = metadata(properties);

        assert_eq!(
            (metadata.title, metadata.author, metadata.subject),
            (
                Some("Tese".into()),
                Some("Ana".into()),
                Some("Física".into())
            )
        );
    }

    #[test]
    fn docx_metadata_ignores_empty_properties() {
        let metadata = metadata("<dc:title>  </dc:title><dc:subject></dc:subject>");

        assert_eq!((metadata.title, metadata.subject), (None, None));
    }

    #[test]
    fn docx_metadata_splits_keywords_on_commas_and_semicolons() {
        let metadata = metadata("<cp:keywords>rust, leitura; notas;; </cp:keywords>");

        assert_eq!(metadata.keywords, ["rust", "leitura", "notas"]);
    }

    #[test]
    fn docx_metadata_reads_created_and_modified_dates() {
        let metadata = metadata(concat!(
            r#"<dcterms:created xsi:type="dcterms:W3CDTF">2026-11-15T10:00:00Z</dcterms:created>"#,
            r#"<dcterms:modified xsi:type="dcterms:W3CDTF">2026-11-16T12:30:00Z</dcterms:modified>"#,
        ));

        // 2026-11-15T10:00:00Z and 2026-11-16T12:30:00Z.
        assert_eq!(
            (metadata.created_at, metadata.modified_at),
            (Some(1_794_736_800_000), Some(1_794_832_200_000))
        );
    }

    #[test]
    fn docx_metadata_puts_comments_and_revision_in_extra() {
        let metadata = metadata(
            "<dc:description>Notas do semestre</dc:description><cp:revision>3</cp:revision>",
        );

        let mut extra = serde_json::Map::new();
        extra.insert("comments".to_string(), "Notas do semestre".into());
        extra.insert("revision".to_string(), "3".into());
        assert_eq!(metadata.extra, extra);
    }

    #[test]
    fn docx_language_comes_from_the_core_properties() {
        let metadata = metadata("<dc:language> pt-BR </dc:language>");

        assert_eq!(metadata.extra.get("language"), Some(&"pt-BR".into()));
    }

    #[test]
    fn docx_without_language_has_none() {
        let absent = metadata("<dc:title>Ata</dc:title>");
        let blank = metadata("<dc:title>Ata</dc:title><dc:language>  </dc:language>");

        let read = [&absent, &blank].map(|m| (m.title.as_deref(), m.extra.get("language")));
        assert_eq!(read, [(Some("Ata"), None); 2]);
    }

    #[test]
    fn docx_metadata_counts_pages_from_explicit_page_breaks() {
        let body = concat!(
            "<w:p><w:r><w:t>Capa</w:t><w:br w:type=\"page\"/></w:r></w:p>",
            "<w:p><w:r><w:t>Um</w:t><w:br/><w:t>Dois</w:t></w:r></w:p>",
            "<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p><w:p><w:r><w:t>Fim</w:t></w:r></w:p>",
        );

        let metadata = read_docx_metadata(&docx(body)).unwrap();

        assert_eq!(metadata.pages, Some(3));
    }

    /// One explicit page break: two pages when counted by breaks.
    const TWO_PAGES_BY_BREAKS: &str = concat!(
        "<w:p><w:r><w:t>Capa</w:t><w:br w:type=\"page\"/></w:r></w:p>",
        "<w:p><w:r><w:t>Fim</w:t></w:r></w:p>",
    );

    #[test]
    fn docx_metadata_pages_come_from_app_properties() {
        let app = app("<Pages>36</Pages><Words>9120</Words>");
        let bytes = docx_with(TWO_PAGES_BY_BREAKS, &[("docProps/app.xml", app.as_bytes())]);

        let metadata = read_docx_metadata(&bytes).unwrap();

        assert_eq!(metadata.pages, Some(36));
    }

    #[test]
    fn docx_metadata_pages_fall_back_to_page_breaks_without_app_properties() {
        let metadata = read_docx_metadata(&docx(TWO_PAGES_BY_BREAKS)).unwrap();

        assert_eq!(metadata.pages, Some(2));
    }

    #[test]
    fn docx_metadata_pages_fall_back_when_app_properties_pages_is_not_a_number() {
        let app = app("<Pages>dez</Pages>");
        let bytes = docx_with(TWO_PAGES_BY_BREAKS, &[("docProps/app.xml", app.as_bytes())]);

        let metadata = read_docx_metadata(&bytes).unwrap();

        assert_eq!(metadata.pages, Some(2));
    }

    #[test]
    fn docx_metadata_is_empty_without_core_xml() {
        let metadata =
            read_docx_metadata(&docx("<w:p><w:r><w:t>Só texto</w:t></w:r></w:p>")).unwrap();

        let expected = Metadata {
            pages: Some(1),
            ..Metadata::default()
        };
        assert_eq!(metadata, expected);
    }

    #[test]
    fn read_docx_fills_model_metadata() {
        let core = core("<dc:title>Tese</dc:title>");
        let bytes = docx_with("", &[("docProps/core.xml", core.as_bytes())]);

        let model = super::super::read_docx(&bytes, None).unwrap();

        assert_eq!(model.metadata, read_docx_metadata(&bytes).unwrap());
    }

    #[test]
    fn a_docx_with_too_many_elements_keeps_its_metadata() {
        let body = "<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>".repeat(100);
        let core = core("<dc:title>Ata</dc:title><dc:creator>Ana</dc:creator>");
        let bytes = docx_with(&body, &[("docProps/core.xml", core.as_bytes())]);

        let read = read_docx_paged_metadata_within(&bytes, 100)
            .map(|(metadata, _)| (metadata.title, metadata.author, metadata.pages));

        let expected = (Some("Ata".into()), Some("Ana".into()), Some(101));
        assert_eq!(read, Ok(expected));
    }

    #[test]
    fn a_docx_with_a_broken_body_still_fails() {
        let deep = "<w:p>".repeat(255) + &"</w:p>".repeat(255);
        let bodies = ["<w:p></w:r>", "<w:p>", deep.as_str()];
        let app = app("<Pages>36</Pages>");
        let parts = [("docProps/app.xml", app.as_bytes())];

        let read: Vec<bool> = bodies
            .iter()
            .flat_map(|body| [docx(body), docx_with(body, &parts)])
            .chain([zip_of(&parts)])
            .map(|bytes| matches!(read_docx_metadata(&bytes), Err(ReadError::Failed(_))))
            .collect();

        assert_eq!(read, [true; 7]);
    }
}
