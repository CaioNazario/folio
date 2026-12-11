//! The metadata of a spreadsheet (spec 12, "Metadados das planilhas"), read
//! from the properties of its package without loading its sheets.

use jiff::Timestamp;
use jiff::civil::DateTime;
use serde_json::{Map, Value};

use super::ods_count::ods_visible_sheets;
use crate::documents::Format;
use crate::model::Metadata;
use crate::readers::{Element, Package, ReadError, core_metadata};

/// The metadata of the spreadsheet `bytes`, of `format` (XLSX or ODS).
pub fn read_sheet_metadata(bytes: &[u8], format: Format) -> Result<Metadata, ReadError> {
    let mut package = Package::open(bytes)?;
    let (mut metadata, sheets) = match format {
        Format::Ods => (ods_metadata(&mut package)?, ods_visible_sheets(bytes)?),
        _ => (
            xlsx_metadata(&mut package)?,
            xlsx_visible_sheets(&mut package)?,
        ),
    };
    metadata.extra.insert("sheets".into(), sheets.into());
    Ok(metadata)
}

/// The sheets of an XLSX shown as tabs: worksheets that are not hidden.
fn xlsx_visible_sheets(package: &mut Package) -> Result<u32, ReadError> {
    let workbook = package.xml("xl/workbook.xml")?;
    let rels = package.optional_xml("xl/_rels/workbook.xml.rels")?;
    let worksheets = rels.as_ref().map(worksheet_ids).unwrap_or_default();
    let shown = workbook.descendants("sheet").into_iter().filter(|sheet| {
        let visible = sheet
            .attribute("state")
            .is_none_or(|state| state == "visible");
        visible
            && sheet
                .attribute("id")
                .is_some_and(|id| worksheets.contains(&id))
    });
    Ok(shown.count() as u32)
}

/// The ODS properties in `meta.xml` (spec 12).
fn ods_metadata(package: &mut Package) -> Result<Metadata, ReadError> {
    let document = package.optional_xml("meta.xml")?;
    let meta = document.as_ref().and_then(|d| d.child("meta"));
    Ok(meta.map(meta_metadata).unwrap_or_default())
}

fn meta_metadata(meta: &Element) -> Metadata {
    let property = |name: &str| property(meta, name);
    Metadata {
        title: property("title"),
        author: property("initial-creator").or_else(|| property("creator")),
        subject: property("subject"),
        keywords: keywords(meta),
        created_at: property("creation-date").and_then(|text| millis(&text)),
        modified_at: property("date").and_then(|text| millis(&text)),
        extra: extra(meta),
        ..Metadata::default()
    }
}

/// The trimmed text of the element `name`; `None` when missing or blank.
fn property(meta: &Element, name: &str) -> Option<String> {
    let text = meta.child(name)?.text();
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Each `meta:keyword`, trimmed, the blank ones left out.
fn keywords(meta: &Element) -> Vec<String> {
    let texts = meta
        .descendants("keyword")
        .into_iter()
        .map(|k| k.text().trim().to_string());
    texts.filter(|k| !k.is_empty()).collect()
}

/// An ODF date (`2026-03-18T21:30:00`, with or without a zone) in ms UTC; a
/// date without a zone is taken as UTC.
fn millis(text: &str) -> Option<i64> {
    if let Ok(instant) = text.parse::<Timestamp>() {
        return Some(instant.as_millisecond());
    }
    let local = text.parse::<DateTime>().ok()?;
    let instant = jiff::tz::TimeZone::UTC.to_timestamp(local).ok()?;
    Some(instant.as_millisecond())
}

/// The comments and the revision, by the names Properties shows.
fn extra(meta: &Element) -> Map<String, Value> {
    let fields = [("comments", "description"), ("revision", "editing-cycles")];
    fields
        .into_iter()
        .filter_map(|(key, name)| Some((key.to_string(), Value::String(property(meta, name)?))))
        .collect()
}

/// The relationship ids of the worksheets, among the parts of a workbook.
fn worksheet_ids(rels: &Element) -> Vec<&str> {
    let is_worksheet = |rel: &&Element| {
        rel.attribute("Type")
            .is_some_and(|t| t.ends_with("/worksheet"))
    };
    let worksheets = rels
        .descendants("Relationship")
        .into_iter()
        .filter(is_worksheet);
    worksheets.filter_map(|rel| rel.attribute("Id")).collect()
}

/// The XLSX properties in `docProps/core.xml`, read as in a DOCX.
fn xlsx_metadata(package: &mut Package) -> Result<Metadata, ReadError> {
    let core = package.optional_xml("docProps/core.xml")?;
    Ok(core.as_ref().map(core_metadata).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use crate::documents::test_docs::write_doc;
    use crate::model::Metadata;
    use crate::readers::test_docx::core;
    use crate::sheets::test_books::{XlsxSheet, ods, ods_meta, ods_table, sheet, with_part, xlsx};
    use crate::workspace::test_env::TestEnv;

    /// The metadata the workspace gives for a file `name` holding `bytes`.
    fn metadata_of(name: &str, bytes: &[u8]) -> Metadata {
        cached_metadata_of(name, bytes).0
    }

    /// The metadata of a file `name` holding `bytes`, and how many rows of
    /// `document_metadata` keep it.
    fn cached_metadata_of(name: &str, bytes: &[u8]) -> (Metadata, i64) {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let path = write_doc(&workspace, name, bytes);
        let id: Uuid = workspace.index_file(&path).unwrap().unwrap().id;
        let metadata = workspace.document_metadata(id).unwrap().unwrap();
        let sql = "SELECT COUNT(*) FROM document_metadata WHERE document_id = ?1";
        let rows = workspace
            .conn()
            .query_row(sql, [id.to_string()], |row| row.get(0));
        (metadata, rows.unwrap())
    }

    /// An ODS of one empty sheet whose `meta.xml` is `meta`.
    fn ods_with_meta(meta: &str) -> Vec<u8> {
        with_part(
            &ods(&ods_table("A", false, "")),
            "meta.xml",
            meta.as_bytes(),
        )
    }

    /// The `extra.sheets` of a file `name` holding `bytes`.
    fn sheet_count(name: &str, bytes: &[u8]) -> Option<serde_json::Value> {
        metadata_of(name, bytes).extra.get("sheets").cloned()
    }

    #[test]
    fn xlsx_metadata_comes_from_core_xml() {
        let properties = "<dc:title>Orçamento</dc:title><dc:creator>Ana</dc:creator>\
             <cp:keywords>casa; 2026</cp:keywords>";
        let core = core(properties);
        let bytes = with_part(
            &xlsx(&[sheet("A", "")]),
            "docProps/core.xml",
            core.as_bytes(),
        );

        let (metadata, cached) = cached_metadata_of("Orçamento.xlsx", &bytes);

        assert_eq!(cached, 1);
        assert_eq!(metadata.title.as_deref(), Some("Orçamento"));
        assert_eq!(metadata.author.as_deref(), Some("Ana"));
        assert_eq!(metadata.keywords, ["casa", "2026"]);
    }

    #[test]
    fn ods_metadata_comes_from_meta_xml() {
        let meta = ods_meta(
            "<dc:title>Notas</dc:title><meta:initial-creator>Bia</meta:initial-creator>\
             <dc:subject>Escola</dc:subject><meta:keyword>prova</meta:keyword>\
             <meta:keyword>2026</meta:keyword><dc:description>Bimestre</dc:description>\
             <meta:editing-cycles>3</meta:editing-cycles>\
             <meta:creation-date>2026-03-18T21:30:00</meta:creation-date>\
             <dc:date>2026-03-19T08:00:00</dc:date>",
        );
        let metadata = metadata_of("Notas.ods", &ods_with_meta(&meta));

        assert_eq!(metadata.title.as_deref(), Some("Notas"));
        assert_eq!(metadata.author.as_deref(), Some("Bia"));
        assert_eq!(metadata.subject.as_deref(), Some("Escola"));
        assert_eq!(metadata.keywords, ["prova", "2026"]);
        assert_eq!(metadata.created_at, Some(1_773_869_400_000));
        assert_eq!(metadata.modified_at, Some(1_773_907_200_000));
        assert_eq!(metadata.extra["comments"], "Bimestre");
        assert_eq!(metadata.extra["revision"], "3");
    }

    #[test]
    fn ods_author_falls_back_to_dc_creator() {
        let meta = ods_meta("<dc:creator>Caio</dc:creator>");
        let bytes = with_part(
            &ods(&ods_table("A", false, "")),
            "meta.xml",
            meta.as_bytes(),
        );

        let metadata = metadata_of("Notas.ods", &bytes);

        assert_eq!(metadata.author.as_deref(), Some("Caio"));
    }

    #[test]
    fn spreadsheet_metadata_counts_visible_sheets() {
        let hidden = XlsxSheet {
            state: Some("hidden"),
            ..sheet("Oculta", "")
        };
        let chart = XlsxSheet {
            chart: true,
            ..sheet("Gráfico", "")
        };
        let book = xlsx(&[sheet("A", ""), hidden, chart, sheet("B", "")]);
        let tables = [ods_table("Oculta", true, ""), ods_table("A", false, "")].concat();

        let counts = [
            sheet_count("Notas.xlsx", &book),
            sheet_count("Notas.ods", &ods(&tables)),
        ];

        assert_eq!(counts, [Some(2.into()), Some(1.into())]);
    }

    #[test]
    fn spreadsheet_without_properties_has_only_the_sheet_count() {
        let metadata = metadata_of("Notas.xlsx", &xlsx(&[sheet("A", "")]));

        let mut expected = Metadata::default();
        expected.extra.insert("sheets".into(), 1.into());
        assert_eq!(metadata, expected);
    }
}
