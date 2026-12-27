//! Document formats, decided by extension (spec 04).

use std::ffi::OsStr;
use std::path::Path;

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};

use crate::paths::os_bytes;

/// A format Folio recognizes (spec 04).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    ts_rs::TS,
)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Format {
    Pdf,
    Docx,
    Md,
    Txt,
    Csv,
    Jpeg,
    Png,
    Xlsx,
    Ods,
    Epub,
    Rtf,
    Odt,
}

impl Format {
    /// Every format, in the order the UI lists them.
    pub const ALL: [Self; 12] = [
        Self::Pdf,
        Self::Docx,
        Self::Md,
        Self::Txt,
        Self::Csv,
        Self::Jpeg,
        Self::Png,
        Self::Xlsx,
        Self::Ods,
        Self::Epub,
        Self::Rtf,
        Self::Odt,
    ];

    /// The formats that convert to one another (spec 08).
    pub const CONVERTIBLE: [Self; 4] = [Self::Pdf, Self::Docx, Self::Md, Self::Txt];

    /// The formats this one converts to: the fixed table of pairs (spec 08).
    pub fn conversion_targets(self) -> Vec<Self> {
        if Self::CONVERTIBLE.contains(&self) {
            let mut targets: Vec<Self> = Self::CONVERTIBLE
                .into_iter()
                .filter(|format| *format != self)
                .collect();
            if self == Self::Pdf {
                targets.extend([Self::Png, Self::Jpeg, Self::Epub]);
            }
            return targets;
        }
        match self {
            Self::Odt => vec![Self::Pdf, Self::Md, Self::Txt],
            Self::Jpeg => vec![Self::Png, Self::Pdf],
            Self::Png => vec![Self::Jpeg, Self::Pdf],
            Self::Xlsx => vec![Self::Csv],
            _ => Vec::new(),
        }
    }

    /// The format of a file named `name`, by extension and ignoring case;
    /// `None` when it is not a document.
    pub fn from_name(name: &OsStr) -> Option<Self> {
        // Read from the bytes: a non-UTF-8 name with `.pdf` is still a PDF.
        let extension = os_bytes::as_bytes(Path::new(name).extension()?).to_ascii_lowercase();
        match extension.as_slice() {
            b"pdf" => Some(Self::Pdf),
            b"docx" => Some(Self::Docx),
            b"md" | b"markdown" => Some(Self::Md),
            b"txt" => Some(Self::Txt),
            b"csv" | b"tsv" => Some(Self::Csv),
            b"jpg" | b"jpeg" => Some(Self::Jpeg),
            b"png" => Some(Self::Png),
            b"xlsx" => Some(Self::Xlsx),
            b"ods" => Some(Self::Ods),
            b"epub" => Some(Self::Epub),
            b"rtf" => Some(Self::Rtf),
            b"odt" => Some(Self::Odt),
            _ => None,
        }
    }

    /// The MIME type, derived from the format and never stored.
    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Md => "text/markdown",
            Self::Txt => "text/plain",
            Self::Csv => "text/csv",
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Ods => "application/vnd.oasis.opendocument.spreadsheet",
            Self::Epub => "application/epub+zip",
            Self::Rtf => "application/rtf",
            Self::Odt => "application/vnd.oasis.opendocument.text",
        }
    }
}

/// Files that never appear even with a document extension: hidden ones
/// (which covers `.folio-tmp-*` and LibreOffice's `.~lock.*#`) and Word's
/// `~$` locks.
pub fn is_ignored_name(name: &OsStr) -> bool {
    let bytes = os_bytes::as_bytes(name);
    bytes.starts_with(b".") || bytes.starts_with(b"~$")
}

impl Format {
    /// The extension a derived file gets: the name in the index, except
    /// for JPEG, which is `jpg`.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            other => other.as_str(),
        }
    }

    /// The name stored in the index.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Md => "md",
            Self::Txt => "txt",
            Self::Csv => "csv",
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Xlsx => "xlsx",
            Self::Ods => "ods",
            Self::Epub => "epub",
            Self::Rtf => "rtf",
            Self::Odt => "odt",
        }
    }
}

impl ToSql for Format {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for Format {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "pdf" => Ok(Self::Pdf),
            "docx" => Ok(Self::Docx),
            "md" => Ok(Self::Md),
            "txt" => Ok(Self::Txt),
            "csv" => Ok(Self::Csv),
            "jpeg" => Ok(Self::Jpeg),
            "png" => Ok(Self::Png),
            "xlsx" => Ok(Self::Xlsx),
            "ods" => Ok(Self::Ods),
            "epub" => Ok(Self::Epub),
            "rtf" => Ok(Self::Rtf),
            "odt" => Ok(Self::Odt),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format_of(name: &str) -> Option<Format> {
        Format::from_name(OsStr::new(name))
    }

    #[test]
    fn format_comes_from_extension_ignoring_case() {
        assert_eq!(format_of("Trabalho.PDF"), Some(Format::Pdf));
        assert_eq!(format_of("Contrato.Docx"), Some(Format::Docx));
        assert_eq!(format_of("notas.md"), Some(Format::Md));
        assert_eq!(format_of("README.MARKDOWN"), Some(Format::Md));
        assert_eq!(format_of("lista.txt"), Some(Format::Txt));
    }

    #[test]
    fn csv_and_tsv_extensions_are_csv() {
        for name in ["dados.csv", "Dados.TSV", "a.b.Csv"] {
            assert_eq!(format_of(name), Some(Format::Csv), "{name}");
        }
    }

    #[test]
    fn jpg_and_jpeg_extensions_are_jpeg() {
        for name in ["foto.jpg", "Foto.JPEG"] {
            assert_eq!(format_of(name), Some(Format::Jpeg), "{name}");
        }
    }

    #[test]
    fn png_extension_is_png() {
        assert_eq!(format_of("Logo.PNG"), Some(Format::Png));
    }

    #[test]
    fn xlsx_extension_is_xlsx() {
        assert_eq!(format_of("Notas.XLSX"), Some(Format::Xlsx));
    }

    #[test]
    fn ods_extension_is_ods() {
        assert_eq!(format_of("Arquivo.ODS"), Some(Format::Ods));
    }

    #[test]
    fn epub_extension_is_epub() {
        assert_eq!(format_of("Arquivo.EPUB"), Some(Format::Epub));
    }

    #[test]
    fn rtf_extension_is_rtf() {
        assert_eq!(format_of("Arquivo.RTF"), Some(Format::Rtf));
    }

    #[test]
    fn odt_extension_is_recognized_case_insensitively() {
        assert_eq!(format_of("Arquivo.ODT"), Some(Format::Odt));
        assert_eq!(format_of("arquivo.odt"), Some(Format::Odt));
    }

    #[test]
    fn mime_type_of_odt_is_opendocument_text() {
        let odt = "application/vnd.oasis.opendocument.text";
        assert_eq!(Format::Odt.mime_type(), odt);
    }

    #[test]
    fn odt_format_is_stored_by_lowercase_name() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();

        assert_eq!(Format::Odt.as_str(), "odt");
        let back: Format = conn
            .query_row("SELECT ?1", [Format::Odt], |row| row.get(0))
            .unwrap();
        assert_eq!(back, Format::Odt);
    }

    #[test]
    fn unknown_extension_is_not_a_document() {
        for name in ["antigo.doc", "planilha.xls", "foto.gif", "Makefile"] {
            assert_eq!(format_of(name), None, "{name}");
        }
    }

    #[test]
    fn non_utf8_name_with_pdf_extension_is_pdf() {
        use std::os::unix::ffi::OsStrExt;
        let name = OsStr::from_bytes(b"relat\xf3rio.pdf");

        assert_eq!(Format::from_name(name), Some(Format::Pdf));
    }

    #[test]
    fn hidden_files_and_word_locks_are_ignored() {
        for name in [
            ".rascunho.pdf",
            ".folio-tmp-a1b2",
            ".~lock.Contrato.docx#",
            "~$ntrato.docx",
        ] {
            assert!(is_ignored_name(OsStr::new(name)), "{name}");
        }
        assert!(!is_ignored_name(OsStr::new("Contrato.docx")));
    }

    #[test]
    fn mime_type_comes_from_format() {
        let docx = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
        assert_eq!(Format::Pdf.mime_type(), "application/pdf");
        assert_eq!(Format::Docx.mime_type(), docx);
        assert_eq!(Format::Md.mime_type(), "text/markdown");
        assert_eq!(Format::Txt.mime_type(), "text/plain");
    }

    #[test]
    fn mime_type_of_new_formats() {
        assert_eq!(Format::Csv.mime_type(), "text/csv");
        assert_eq!(Format::Jpeg.mime_type(), "image/jpeg");
        assert_eq!(Format::Png.mime_type(), "image/png");
    }

    #[test]
    fn new_formats_are_stored_by_lowercase_name() {
        let names = [
            (Format::Csv, "csv"),
            (Format::Jpeg, "jpeg"),
            (Format::Png, "png"),
        ];
        for (format, name) in names {
            assert_eq!(format.as_str(), name);
        }
    }

    #[test]
    fn new_formats_survive_a_trip_through_sql() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        for format in [Format::Csv, Format::Jpeg, Format::Png] {
            let back: Format = conn
                .query_row("SELECT ?1", [format], |row| row.get(0))
                .unwrap();
            assert_eq!(back, format);
        }
    }

    #[test]
    fn mime_type_of_spreadsheet_epub_and_rtf_formats() {
        let xlsx = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
        assert_eq!(Format::Xlsx.mime_type(), xlsx);
        let ods = "application/vnd.oasis.opendocument.spreadsheet";
        assert_eq!(Format::Ods.mime_type(), ods);
        assert_eq!(Format::Epub.mime_type(), "application/epub+zip");
        assert_eq!(Format::Rtf.mime_type(), "application/rtf");
    }

    #[test]
    fn spreadsheet_epub_and_rtf_formats_are_stored_by_lowercase_name() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        let names = [
            (Format::Xlsx, "xlsx"),
            (Format::Ods, "ods"),
            (Format::Epub, "epub"),
            (Format::Rtf, "rtf"),
        ];
        for (format, name) in names {
            assert_eq!(format.as_str(), name);
            let back: Format = conn
                .query_row("SELECT ?1", [format], |row| row.get(0))
                .unwrap();
            assert_eq!(back, format);
        }
    }

    #[test]
    fn text_formats_still_convert_to_one_another() {
        for source in Format::CONVERTIBLE {
            let targets = source.conversion_targets();
            for target in Format::CONVERTIBLE {
                assert_eq!(targets.contains(&target), target != source);
            }
        }
    }

    #[test]
    fn jpg_converts_to_png() {
        assert!(Format::Jpeg.conversion_targets().contains(&Format::Png));
    }

    #[test]
    fn pdf_converts_to_epub() {
        assert!(Format::Pdf.conversion_targets().contains(&Format::Epub));
    }

    #[test]
    fn pdf_converts_to_png_and_jpg() {
        let targets = Format::Pdf.conversion_targets();
        assert!(targets.contains(&Format::Png));
        assert!(targets.contains(&Format::Jpeg));
    }

    #[test]
    fn images_convert_to_pdf() {
        assert!(Format::Jpeg.conversion_targets().contains(&Format::Pdf));
        assert!(Format::Png.conversion_targets().contains(&Format::Pdf));
    }

    #[test]
    fn jpeg_files_get_the_jpg_extension() {
        assert_eq!(Format::Jpeg.extension(), "jpg");
        assert_eq!(Format::Png.extension(), "png");
    }

    #[test]
    fn png_converts_to_jpg() {
        assert!(Format::Png.conversion_targets().contains(&Format::Jpeg));
    }

    #[test]
    fn odt_converts_to_pdf() {
        assert!(Format::Odt.conversion_targets().contains(&Format::Pdf));
    }

    #[test]
    fn odt_converts_to_md_and_txt() {
        let targets = Format::Odt.conversion_targets();
        assert!(targets.contains(&Format::Md));
        assert!(targets.contains(&Format::Txt));
    }

    #[test]
    fn xlsx_converts_to_csv() {
        assert!(Format::Xlsx.conversion_targets().contains(&Format::Csv));
    }

    #[test]
    fn odt_does_not_convert_to_docx() {
        assert!(!Format::Odt.conversion_targets().contains(&Format::Docx));
    }

    #[test]
    fn formats_without_pairs_have_no_targets() {
        for format in [Format::Csv, Format::Epub, Format::Rtf] {
            assert_eq!(format.conversion_targets(), Vec::<Format>::new());
        }
    }

    #[test]
    fn convertible_formats_are_the_four_text_and_office_ones() {
        let expected = [Format::Pdf, Format::Docx, Format::Md, Format::Txt];
        assert_eq!(Format::CONVERTIBLE, expected);
        assert!(expected.iter().all(|format| Format::ALL.contains(format)));
    }
}
