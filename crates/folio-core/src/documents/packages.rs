//! Signatures of the formats packaged as ZIP with a `mimetype` entry: ODS
//! (spec 12), ODT (spec 16) and EPUB (spec 14).

use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use zip::ZipArchive;

use super::Signature;

type Archive = ZipArchive<File>;

const ODS_MIMETYPE: &[u8] = b"application/vnd.oasis.opendocument.spreadsheet";
const ODT_MIMETYPE: &[u8] = b"application/vnd.oasis.opendocument.text";
const EPUB_MIMETYPE: &[u8] = b"application/epub+zip";

const NOT_VALID: Signature = Signature {
    valid: false,
    protected: false,
};

/// An ODS is a ZIP whose `mimetype` entry names a spreadsheet; it is
/// password protected when its manifest declares encrypted entries.
pub(super) fn ods_signature(path: &Path) -> Signature {
    opendocument_signature(path, ODS_MIMETYPE)
}

/// An ODT is the same package with a text `mimetype` (spec 16).
pub(super) fn odt_signature(path: &Path) -> Signature {
    opendocument_signature(path, ODT_MIMETYPE)
}

fn opendocument_signature(path: &Path, mimetype: &[u8]) -> Signature {
    let Some(mut zip) = open_zip(path) else {
        return NOT_VALID;
    };
    if !has_mimetype(&mut zip, mimetype) {
        return NOT_VALID;
    }
    Signature {
        valid: true,
        protected: manifest_encrypts(&mut zip),
    }
}

/// An EPUB is a ZIP whose `mimetype` entry names an EPUB; it is protected
/// when locked by DRM (spec 14).
pub(super) fn epub_signature(path: &Path) -> Signature {
    let Some(mut zip) = open_zip(path) else {
        return NOT_VALID;
    };
    if !has_mimetype(&mut zip, EPUB_MIMETYPE) {
        return NOT_VALID;
    }
    Signature {
        valid: true,
        protected: has_drm(&mut zip),
    }
}

/// A real manifest has a few KB; only its first MiB is searched (spec 12).
const MANIFEST_PROBE_LEN: u64 = 1024 * 1024;

/// The manifest names `encryption-data` (with any namespace prefix).
fn manifest_encrypts(zip: &mut Archive) -> bool {
    let manifest = read_entry_prefix(zip, "META-INF/manifest.xml", MANIFEST_PROBE_LEN);
    manifest.is_some_and(|xml| xml.windows(15).any(|w| w == b"encryption-data"))
}

/// The licenses of Adobe ADEPT and Readium LCP.
const DRM_LICENSES: [&str; 2] = ["META-INF/rights.xml", "META-INF/license.lcpl"];

fn has_drm(zip: &mut Archive) -> bool {
    if DRM_LICENSES
        .iter()
        .any(|name| zip.index_for_name(name).is_some())
    {
        return true;
    }
    if zip.index_for_name(ENCRYPTION).is_none() {
        return false;
    }
    // Too large or unreadable: the book may not be whole, so it does not open.
    read_entry(zip, ENCRYPTION, ENCRYPTION_LIMIT).is_none_or(|xml| encrypts_content(&xml))
}

const ENCRYPTION: &str = "META-INF/encryption.xml";

/// A real `encryption.xml` has a few KB (spec 14).
const ENCRYPTION_LIMIT: u64 = 1024 * 1024;

/// The algorithms that only obfuscate fonts (spec 14): a book listing just
/// these has no DRM.
const FONT_OBFUSCATION: [&str; 2] = [
    "http://www.idpf.org/2008/embedding",
    "http://ns.adobe.com/pdf/enc#RC",
];

/// `encryption.xml` has an `EncryptedData` whose method is not font
/// obfuscation, or that has no method at all, or it is not legible XML.
fn encrypts_content(xml: &[u8]) -> bool {
    let mut reader = Reader::from_reader(xml);
    // Whether the current `EncryptedData` has a font obfuscation method.
    let mut obfuscated = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) if e.local_name().as_ref() == DATA => obfuscated = false,
            Ok(Event::Empty(e)) if e.local_name().as_ref() == DATA => return true,
            Ok(Event::Start(e) | Event::Empty(e)) if e.local_name().as_ref() == METHOD => {
                obfuscated = is_font_obfuscation(&e);
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == DATA && !obfuscated => return true,
            // An XML that cannot be read may hide anything (spec 14).
            Err(_) => return true,
            Ok(Event::Eof) => return false,
            _ => {}
        }
    }
}

const DATA: &str = "EncryptedData";
const METHOD: &str = "EncryptionMethod";

fn is_font_obfuscation(method: &BytesStart) -> bool {
    let algorithm = method.try_get_attribute("Algorithm").ok().flatten();
    algorithm.is_some_and(|a| FONT_OBFUSCATION.contains(&a.value.as_ref()))
}

/// The ZIP at `path`; only its central directory is read.
fn open_zip(path: &Path) -> Option<Archive> {
    ZipArchive::new(File::open(path).ok()?).ok()
}

/// A real `mimetype` entry is a few dozen bytes.
const MIMETYPE_LIMIT: u64 = 256;

fn has_mimetype(zip: &mut Archive, expected: &[u8]) -> bool {
    read_entry(zip, "mimetype", MIMETYPE_LIMIT)
        .is_some_and(|mimetype| mimetype.trim_ascii() == expected)
}

/// The entry `name` inflated whole; `None` when it is missing, unreadable
/// or inflates past `limit` bytes.
fn read_entry(zip: &mut Archive, name: &str, limit: u64) -> Option<Vec<u8>> {
    let bytes = read_entry_prefix(zip, name, limit + 1)?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

/// Up to `len` inflated bytes from the start of the entry `name`; `None`
/// when it is missing or unreadable.
fn read_entry_prefix(zip: &mut Archive, name: &str, len: u64) -> Option<Vec<u8>> {
    let entry = zip.by_name(name).ok()?;
    let mut bytes = Vec::new();
    entry.take(len).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use super::super::{Format, Signature, check_signature};

    const VALID: Signature = Signature {
        valid: true,
        protected: false,
    };

    const INVALID: Signature = Signature {
        valid: false,
        protected: false,
    };

    use super::ODS_MIMETYPE as ODS;

    fn check(format: Format, content: &[u8]) -> Signature {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("arquivo");
        fs::write(&path, content).unwrap();
        check_signature(format, &path)
    }

    /// A ZIP with the given entries and contents, stored uncompressed.
    fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, content) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn ods_zip_with_spreadsheet_mimetype_is_valid() {
        let content = zip_of(&[("mimetype", ODS), ("content.xml", b"<office/>")]);

        assert_eq!(check(Format::Ods, &content), VALID);
    }

    #[test]
    fn ods_zip_without_mimetype_entry_is_invalid() {
        let content = zip_of(&[("content.xml", b"<office/>")]);

        assert_eq!(check(Format::Ods, &content), INVALID);
    }

    #[test]
    fn ods_zip_with_other_mimetype_is_invalid() {
        let odt = b"application/vnd.oasis.opendocument.text";
        let content = zip_of(&[("mimetype", odt), ("content.xml", b"<office/>")]);

        assert_eq!(check(Format::Ods, &content), INVALID);
    }

    #[test]
    fn ods_mimetype_with_surrounding_whitespace_is_valid() {
        let mimetype = [b"  ", ODS, b"\r\n"].concat();
        let content = zip_of(&[("mimetype", &mimetype), ("content.xml", b"<office/>")]);

        assert_eq!(check(Format::Ods, &content), VALID);
    }

    #[test]
    fn ods_with_encryption_data_in_manifest_is_valid_protected() {
        let manifest = br#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0">
  <manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml">
    <manifest:encryption-data manifest:checksum-type="SHA1/1K" manifest:checksum="x">
      <manifest:algorithm manifest:algorithm-name="Blowfish CFB" manifest:initialisation-vector="y"/>
    </manifest:encryption-data>
  </manifest:file-entry>
</manifest:manifest>"#;
        let entries = [
            ("mimetype", ODS),
            ("META-INF/manifest.xml", manifest.as_slice()),
            ("content.xml", b"cifrado"),
        ];

        assert_eq!(
            check(Format::Ods, &zip_of(&entries)),
            Signature {
                valid: true,
                protected: true
            }
        );
    }

    use super::ODT_MIMETYPE as ODT;

    #[test]
    fn odt_zip_with_text_mimetype_is_valid() {
        let content = zip_of(&[("mimetype", ODT), ("content.xml", b"<office/>")]);

        assert_eq!(check(Format::Odt, &content), VALID);
    }

    #[test]
    fn odt_mimetype_with_surrounding_whitespace_is_valid() {
        let mimetype = [b"  ", ODT, b"\r\n"].concat();
        let content = zip_of(&[("mimetype", &mimetype), ("content.xml", b"<office/>")]);

        assert_eq!(check(Format::Odt, &content), VALID);
    }

    #[test]
    fn odt_zip_without_mimetype_entry_is_invalid() {
        let content = zip_of(&[("content.xml", b"<office/>")]);

        assert_eq!(check(Format::Odt, &content), INVALID);
    }

    #[test]
    fn odt_zip_with_spreadsheet_mimetype_is_invalid() {
        let content = zip_of(&[("mimetype", ODS), ("content.xml", b"<office/>")]);

        assert_eq!(check(Format::Odt, &content), INVALID);
    }

    #[test]
    fn odt_that_is_not_a_zip_is_invalid() {
        assert_eq!(check(Format::Odt, b"Ol\xc3\xa1, mundo\n"), INVALID);
    }

    #[test]
    fn odt_with_encryption_data_in_manifest_is_valid_protected() {
        let manifest = br#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0">
  <manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml">
    <manifest:encryption-data manifest:checksum-type="SHA1/1K" manifest:checksum="x">
      <manifest:algorithm manifest:algorithm-name="Blowfish CFB" manifest:initialisation-vector="y"/>
    </manifest:encryption-data>
  </manifest:file-entry>
</manifest:manifest>"#;
        let entries = [
            ("mimetype", ODT),
            ("META-INF/manifest.xml", manifest.as_slice()),
            ("content.xml", b"cifrado"),
        ];

        assert_eq!(
            check(Format::Odt, &zip_of(&entries)),
            Signature {
                valid: true,
                protected: true
            }
        );
    }

    use super::EPUB_MIMETYPE as EPUB;

    /// An EPUB with `extra` entries after the mimetype and the container.
    fn epub_with(extra: &[(&str, &[u8])]) -> Vec<u8> {
        let base: [(&str, &[u8]); 2] = [
            ("mimetype", EPUB),
            ("META-INF/container.xml", b"<container/>"),
        ];
        zip_of(&[base.as_slice(), extra].concat())
    }

    #[test]
    fn epub_zip_with_epub_mimetype_is_valid() {
        assert_eq!(check(Format::Epub, &epub_with(&[])), VALID);
    }

    #[test]
    fn epub_zip_without_mimetype_entry_is_invalid() {
        let content = zip_of(&[("META-INF/container.xml", b"<container/>")]);

        assert_eq!(check(Format::Epub, &content), INVALID);
    }

    #[test]
    fn epub_zip_with_other_mimetype_is_invalid() {
        let content = zip_of(&[
            ("mimetype", ODS),
            ("META-INF/container.xml", b"<container/>"),
        ]);

        assert_eq!(check(Format::Epub, &content), INVALID);
    }

    const PROTECTED: Signature = Signature {
        valid: true,
        protected: true,
    };

    #[test]
    fn epub_with_adobe_rights_xml_is_drm_protected() {
        let content = epub_with(&[("META-INF/rights.xml", b"<adept:rights/>")]);

        assert_eq!(check(Format::Epub, &content), PROTECTED);
    }

    #[test]
    fn epub_with_lcp_license_is_drm_protected() {
        let content = epub_with(&[("META-INF/license.lcpl", b"{}")]);

        assert_eq!(check(Format::Epub, &content), PROTECTED);
    }

    const IDPF_FONT: &str = "http://www.idpf.org/2008/embedding";
    const ADOBE_FONT: &str = "http://ns.adobe.com/pdf/enc#RC";
    const AES: &str = "http://www.w3.org/2001/04/xmlenc#aes128-cbc";

    /// An `encryption.xml` with one `EncryptedData` per entry: its method's
    /// algorithm, or no method at all.
    fn encryption_xml(algorithms: &[Option<&str>]) -> Vec<u8> {
        let data = algorithms.iter().map(|algorithm| {
            let method = algorithm
                .map(|a| format!(r#"<enc:EncryptionMethod Algorithm="{a}"/>"#))
                .unwrap_or_default();
            format!(r#"<enc:EncryptedData>{method}<enc:CipherData><enc:CipherReference URI="OEBPS/x"/></enc:CipherData></enc:EncryptedData>"#)
        });
        let ns = r#"xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#""#;
        format!("<encryption {ns}>{}</encryption>", data.collect::<String>()).into_bytes()
    }

    #[test]
    fn epub_encrypting_content_with_other_algorithm_is_drm_protected() {
        let xml = encryption_xml(&[Some(IDPF_FONT), Some(AES)]);
        let content = epub_with(&[("META-INF/encryption.xml", &xml)]);

        assert_eq!(check(Format::Epub, &content), PROTECTED);
    }

    #[test]
    fn epub_with_only_obfuscated_fonts_is_not_protected() {
        let xml = encryption_xml(&[Some(IDPF_FONT), Some(ADOBE_FONT)]);
        let content = epub_with(&[("META-INF/encryption.xml", &xml)]);

        assert_eq!(check(Format::Epub, &content), VALID);
    }

    #[test]
    fn epub_with_encrypted_data_missing_its_method_is_drm_protected() {
        let xml = encryption_xml(&[Some(IDPF_FONT), None]);
        let content = epub_with(&[("META-INF/encryption.xml", &xml)]);

        assert_eq!(check(Format::Epub, &content), PROTECTED);
    }

    #[test]
    fn epub_with_unreadable_encryption_xml_is_drm_protected() {
        let xml = b"<encryption><EncryptedData></encryption>";
        let content = epub_with(&[("META-INF/encryption.xml", xml)]);

        assert_eq!(check(Format::Epub, &content), PROTECTED);
    }

    #[test]
    fn epub_with_encryption_xml_over_1_mib_is_drm_protected() {
        let fonts_only = encryption_xml(&[Some(IDPF_FONT)]);
        let xml = [fonts_only, vec![b' '; 1024 * 1024]].concat();
        let content = epub_with(&[("META-INF/encryption.xml", &xml)]);

        assert_eq!(check(Format::Epub, &content), PROTECTED);
    }
}
