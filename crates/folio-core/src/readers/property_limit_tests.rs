//! The node limit of the property parts of the Office and OpenDocument
//! packages.

use super::test_docx::{app, core, docx_with, zip_of};
use super::test_odt::{meta_xml, odt_with};
use super::{MAX_PACKAGE_NODES, ReadError, read_docx_metadata, read_odt_metadata};
use crate::documents::Format;
use crate::sheets::read_sheet_metadata;

/// The properties part `xml` with `count` more elements at its end.
fn padded(xml: &str, count: usize) -> Vec<u8> {
    let end = xml.rfind("</").unwrap();
    let padding = "<a/>".repeat(count);
    format!("{}{padding}{}", &xml[..end], &xml[end..]).into_bytes()
}

/// What reading each package gives when one of its property parts holds
/// `count` more elements.
fn read_padded(count: usize) -> [Result<(), ReadError>; 5] {
    let core = padded(&core(""), count);
    let app = padded(&app(""), count);
    let meta = padded(&meta_xml(""), count);
    let core = [("docProps/core.xml", core.as_slice())];
    let app = [("docProps/app.xml", app.as_slice())];
    let meta = [("meta.xml", meta.as_slice())];
    let sheets = |parts, format| read_sheet_metadata(&zip_of(parts), format).map(drop);
    let xlsx = [core[0], ("xl/workbook.xml", b"<workbook/>".as_slice())];
    let ods = [meta[0], ("content.xml", b"<document-content/>".as_slice())];
    [
        read_docx_metadata(&docx_with("", &core)).map(drop),
        read_docx_metadata(&docx_with("", &app)).map(drop),
        sheets(&xlsx, Format::Xlsx),
        sheets(&ods, Format::Ods),
        read_odt_metadata(&odt_with("", "", &meta)).map(drop),
    ]
}

#[test]
fn properties_with_too_many_elements_are_refused() {
    // The rest of each part takes far fewer than the 100 nodes left.
    let read = [MAX_PACKAGE_NODES - 100, MAX_PACKAGE_NODES].map(read_padded);

    let refused = || Err(ReadError::Failed("too many XML nodes".into()));
    let expected = [[(); 5].map(Ok), [(); 5].map(|()| refused())];
    assert_eq!(read, expected);
}
