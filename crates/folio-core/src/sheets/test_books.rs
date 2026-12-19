//! Workbooks written in the tests (spec 12: no spreadsheet is versioned,
//! except the protected XLSX).

use crate::readers::test_docx::zip_of;

/// A sheet of a test XLSX.
pub struct XlsxSheet<'a> {
    pub name: &'a str,
    /// `hidden` or `veryHidden`; `None` is visible.
    pub state: Option<&'a str>,
    /// A chart sheet has no cells.
    pub chart: bool,
    /// The content of `<sheetData>`.
    pub data: &'a str,
}

/// A visible worksheet named `name` whose `<sheetData>` is `data`.
pub fn sheet<'a>(name: &'a str, data: &'a str) -> XlsxSheet<'a> {
    XlsxSheet {
        name,
        state: None,
        chart: false,
        data,
    }
}

/// What `styles.xml` and the feature property bag of a test XLSX hold.
#[derive(Default)]
pub struct Styles {
    /// The `<font>` elements; the first one is the default font.
    pub fonts: Vec<String>,
    /// The `<xf>` elements of `<cellXfs>`, so `s="N"` picks the Nth.
    pub xfs: Vec<String>,
    /// `featurePropertyBag.xml`, when the workbook has one.
    pub bag: Option<String>,
    /// A `styles.xml` written as is, instead of the one made of the rest.
    pub raw: Option<String>,
}

/// A `<font>` of `size` points, bold and italic as told.
pub fn font(bold: bool, italic: bool, size: f32) -> String {
    let flag = |on, tag| {
        if on {
            format!("<{tag}/>")
        } else {
            String::new()
        }
    };
    let (b, i) = (flag(bold, "b"), flag(italic, "i"));
    format!(r#"<font>{b}{i}<sz val="{size}"/><name val="Calibri"/></font>"#)
}

/// An `<xf>` of the font `font_id`, aligned as `align` (`left`...) and
/// carrying the cell control `control` (`<xfComplement i=...>`), if any.
pub fn xf(font_id: usize, align: Option<&str>, control: Option<u32>) -> String {
    let align = align
        .map(|a| format!(r#"<alignment horizontal="{a}"/>"#))
        .unwrap_or_default();
    let control = control.map(|i| format!(r#"<extLst><ext uri="{{C7286773-470A-42A8-94C5-96B5CB345126}}" xmlns:xfpb="http://schemas.microsoft.com/office/spreadsheetml/2022/featurepropertybag"><xfpb:xfComplement i="{i}"/></ext></extLst>"#));
    let control = control.unwrap_or_default();
    format!(r#"<xf numFmtId="0" fontId="{font_id}">{align}{control}</xf>"#)
}

/// The `featurePropertyBag.xml` Excel writes for a workbook with a check box:
/// the control of `<xfComplement i="0"/>` is the bag `Checkbox`.
pub const CHECKBOX_BAG: &str = r#"<?xml version="1.0" encoding="UTF-8"?><FeaturePropertyBags xmlns="http://schemas.microsoft.com/office/spreadsheetml/2022/featurepropertybag"><bag type="Checkbox"/><bag type="XFControls"><bagId k="CellControl">0</bagId></bag><bag type="XFComplement"><bagId k="XFControls">1</bagId></bag><bag type="XFComplements" extRef="XFComplementsMapperExtRef"><a k="MappedFeaturePropertyBags"><bagId>2</bagId></a></bag></FeaturePropertyBags>"#;

/// An XLSX with `sheets`, in order, and the `styles`.
pub fn xlsx_with_styles(sheets: &[XlsxSheet], styles: &Styles) -> Vec<u8> {
    let mut parts = xlsx_parts(sheets, &[], false);
    parts[3].1 = styles
        .raw
        .clone()
        .unwrap_or_else(|| look_styles_xml(styles));
    if let Some(bag) = &styles.bag {
        parts.push((
            "xl/featurePropertyBag/featurePropertyBag.xml".into(),
            bag.clone(),
        ));
    }
    zip_parts(&parts)
}

fn look_styles_xml(styles: &Styles) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="{}">{}</fonts><cellXfs count="{}">{}</cellXfs></styleSheet>"#,
        styles.fonts.len(),
        styles.fonts.concat(),
        styles.xfs.len(),
        styles.xfs.concat()
    )
}

/// An XLSX with `sheets`, in order, and the styles `cell_formats` (the
/// `numFmtId` of each `<xf>`, so `s="N"` picks the Nth).
pub fn xlsx_styled(sheets: &[XlsxSheet], cell_formats: &[u32], date1904: bool) -> Vec<u8> {
    zip_parts(&xlsx_parts(sheets, cell_formats, date1904))
}

fn zip_parts(parts: &[(String, String)]) -> Vec<u8> {
    let entries: Vec<(&str, &[u8])> = parts
        .iter()
        .map(|(name, xml)| (name.as_str(), xml.as_bytes()))
        .collect();
    zip_of(&entries)
}

/// An XLSX with the sheet `name`, whose `<sheetData>` is `data`, with `head`
/// before the data and `tail` after it (in the `<worksheet>`), and the
/// `extra` parts, named and written as they are.
pub fn xlsx_with_layout(name: &str, layout: (&str, &str, &str), extra: &[(&str, &str)]) -> Vec<u8> {
    xlsx_with_layout_dropping("", name, layout, extra)
}

/// `xlsx_with_layout` without the part `dropped`.
pub fn xlsx_with_layout_dropping(
    dropped: &str,
    name: &str,
    (head, data, tail): (&str, &str, &str),
    extra: &[(&str, &str)],
) -> Vec<u8> {
    let mut parts = xlsx_parts(&[sheet(name, data)], &[], false);
    let xml = &mut parts[4].1;
    *xml = xml
        .replace("<sheetData>", &format!("{head}<sheetData>"))
        .replace("</worksheet>", &format!("{tail}</worksheet>"));
    parts.extend(extra.iter().map(|(n, c)| (n.to_string(), c.to_string())));
    parts.retain(|(name, _)| name != dropped);
    zip_parts(&parts)
}

pub const REL_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A book whose sheet holds `data` and points to a table part for each of `tables`: its XML,
/// or none when the part is missing.
pub fn book_with_tables(data: &str, tables: &[Option<&str>]) -> Vec<u8> {
    book_with_tables_dropping("", data, tables)
}

/// `book_with_tables` without the part `dropped`.
pub fn book_with_tables_dropping(dropped: &str, data: &str, tables: &[Option<&str>]) -> Vec<u8> {
    let ids = 1..=tables.len();
    let parts: String = ids
        .clone()
        .map(|n| format!(r#"<tablePart xmlns:r="{REL_NS}" r:id="rId{n}"/>"#))
        .collect();
    let rels: String = ids
        .map(|n| format!(r#"<Relationship Id="rId{n}" Target="../tables/table{n}.xml"/>"#))
        .collect();
    let rels = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
    );
    let names: Vec<String> = (1..=tables.len())
        .map(|n| format!("xl/tables/table{n}.xml"))
        .collect();
    let mut extra = vec![("xl/worksheets/_rels/sheet1.xml.rels", rels.as_str())];
    for (name, xml) in names.iter().zip(tables) {
        extra.extend(xml.map(|xml| (name.as_str(), xml)));
    }
    xlsx_with_layout_dropping(dropped, "Dados", ("", data, &parts), &extra)
}

/// An XLSX with `sheets`, in order, without styles.
pub fn xlsx(sheets: &[XlsxSheet]) -> Vec<u8> {
    xlsx_styled(sheets, &[], false)
}

fn xlsx_parts(sheets: &[XlsxSheet], cell_formats: &[u32], date1904: bool) -> Vec<(String, String)> {
    let mut parts = vec![
        ("_rels/.rels".to_string(), PACKAGE_RELS.to_string()),
        (
            "xl/workbook.xml".to_string(),
            workbook_xml(sheets, date1904),
        ),
        (
            "xl/_rels/workbook.xml.rels".to_string(),
            workbook_rels(sheets),
        ),
        ("xl/styles.xml".to_string(), styles_xml(cell_formats)),
    ];
    for (index, sheet) in sheets.iter().enumerate() {
        parts.push((sheet_path(index, sheet.chart), sheet_xml(sheet)));
    }
    parts
}

const PACKAGE_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

fn workbook_xml(sheets: &[XlsxSheet], date1904: bool) -> String {
    let entries: String = (1..).zip(sheets).map(sheet_entry).collect();
    let pr = if date1904 {
        r#"<workbookPr date1904="1"/>"#
    } else {
        ""
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">{pr}<sheets>{entries}</sheets></workbook>"#
    )
}

/// The `<sheet>` of the workbook for the sheet numbered `id`.
fn sheet_entry((id, sheet): (usize, &XlsxSheet)) -> String {
    let state = sheet
        .state
        .map(|s| format!(r#" state="{s}""#))
        .unwrap_or_default();
    format!(
        r#"<sheet name="{}" sheetId="{id}"{state} r:id="rId{id}"/>"#,
        sheet.name
    )
}

fn workbook_rels(sheets: &[XlsxSheet]) -> String {
    let rels: String = sheets
        .iter()
        .enumerate()
        .map(|(index, sheet)| {
            let kind = if sheet.chart { "chartsheet" } else { "worksheet" };
            let target = sheet_path(index, sheet.chart).replacen("xl/", "", 1);
            format!(
                r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}" Target="{target}"/>"#,
                index + 1
            )
        })
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
    )
}

fn styles_xml(cell_formats: &[u32]) -> String {
    let xfs: String = cell_formats
        .iter()
        .map(|id| format!(r#"<xf numFmtId="{id}" applyNumberFormat="1"/>"#))
        .collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cellXfs count="{}">{xfs}</cellXfs></styleSheet>"#,
        cell_formats.len()
    )
}

fn sheet_path(index: usize, chart: bool) -> String {
    let folder = if chart { "chartsheets" } else { "worksheets" };
    format!("xl/{folder}/sheet{}.xml", index + 1)
}

fn sheet_xml(sheet: &XlsxSheet) -> String {
    let ns = r#"xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main""#;
    if sheet.chart {
        return format!(r#"<?xml version="1.0" encoding="UTF-8"?><chartsheet {ns}/>"#);
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><worksheet {ns}><sheetData>{}</sheetData></worksheet>"#,
        sheet.data
    )
}

/// An inline text cell at `at`.
pub fn text(at: &str, value: &str) -> String {
    format!(r#"<c r="{at}" t="inlineStr"><is><t>{value}</t></is></c>"#)
}

/// A number cell at `at`.
pub fn number(at: &str, value: &str) -> String {
    format!(r#"<c r="{at}"><v>{value}</v></c>"#)
}

/// A row numbered `number`, from 1, with `cells`.
pub fn row(number: u32, cells: &[String]) -> String {
    format!(r#"<row r="{number}">{}</row>"#, cells.concat())
}

/// An ODS whose `<office:spreadsheet>` holds `tables`, with the automatic
/// style `hidden` that hides a table.
pub fn ods(tables: &str) -> Vec<u8> {
    let content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3"><office:automatic-styles><style:style style:name="hidden" style:family="table"><style:table-properties table:display="false"/></style:style></office:automatic-styles><office:body><office:spreadsheet>{tables}</office:spreadsheet></office:body></office:document-content>"#
    );
    let mimetype = b"application/vnd.oasis.opendocument.spreadsheet".as_slice();
    zip_of(&[
        ("mimetype", mimetype),
        ("META-INF/manifest.xml", ODS_MANIFEST.as_bytes()),
        ("content.xml", content.as_bytes()),
    ])
}

const ODS_MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>"#;

/// An ODS table named `name` with `rows` (`<table:table-row>` elements);
/// `hidden` gives it the style that hides it.
pub fn ods_table(name: &str, hidden: bool, rows: &str) -> String {
    let style = if hidden {
        r#" table:style-name="hidden""#
    } else {
        ""
    };
    format!(r#"<table:table table:name="{name}"{style}>{rows}</table:table>"#)
}

/// The ZIP `package` with one more part `name`, deflated.
pub fn with_part(package: &[u8], name: &str, content: &[u8]) -> Vec<u8> {
    use std::io::{Cursor, Write};
    let mut zip = zip::ZipWriter::new_append(Cursor::new(package.to_vec())).unwrap();
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file(name, options).unwrap();
    zip.write_all(content).unwrap();
    zip.finish().unwrap().into_inner()
}

/// The ZIP `package` with each part passed through `change`, which gives its
/// new name and content; a part that is not UTF-8 goes as it is.
pub fn map_parts(package: &[u8], change: impl Fn(&str, String) -> (String, String)) -> Vec<u8> {
    use std::io::{Cursor, Read};
    let mut archive = zip::ZipArchive::new(Cursor::new(package)).unwrap();
    let mut parts = Vec::new();
    for index in 0..archive.len() {
        let mut part = archive.by_index(index).unwrap();
        let name = part.name().unwrap().into_owned();
        let mut bytes = Vec::new();
        part.read_to_end(&mut bytes).unwrap();
        parts.push(changed(&change, name, bytes));
    }
    let entries: Vec<(&str, &[u8])> = parts
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    zip_of(&entries)
}

fn changed(
    change: &impl Fn(&str, String) -> (String, String),
    name: String,
    bytes: Vec<u8>,
) -> (String, Vec<u8>) {
    match String::from_utf8(bytes) {
        Ok(content) => {
            let (name, content) = change(&name, content);
            (name, content.into_bytes())
        }
        Err(raw) => (name, raw.into_bytes()),
    }
}

/// An ODS row repeated `repeats` times: `empty` empty cells, then a text
/// cell `value` repeated `count` times.
pub fn ods_row(repeats: u32, empty: u32, value: &str, count: u32) -> String {
    let gap = if empty > 0 {
        format!(r#"<table:table-cell table:number-columns-repeated="{empty}"/>"#)
    } else {
        String::new()
    };
    let cell = format!(
        r#"<table:table-cell office:value-type="string" table:number-columns-repeated="{count}"><text:p>{value}</text:p></table:table-cell>"#
    );
    format!(
        r#"<table:table-row table:number-rows-repeated="{repeats}">{gap}{cell}</table:table-row>"#
    )
}

/// `repeats` empty ODS rows.
pub fn ods_empty_rows(repeats: u32) -> String {
    format!(
        r#"<table:table-row table:number-rows-repeated="{repeats}"><table:table-cell/></table:table-row>"#
    )
}

/// A `meta.xml` holding the elements `properties` in `<office:meta>`.
pub fn ods_meta(properties: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/"><office:meta>{properties}</office:meta></office:document-meta>"#
    )
}
