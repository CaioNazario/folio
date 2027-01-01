//! The fonts of a book (spec 14, "CSS do livro" and "DRM e fontes
//! ofuscadas"): recognized by signature and deobfuscated.

use std::collections::HashMap;

use sha1::{Digest, Sha1};

use super::package::{optional_package_part, resolve};
use crate::readers::{Element, Package};

/// A font larger than this is not embedded.
pub const FONT_LIMIT: u64 = 10 * 1024 * 1024;

/// The MIME type of a font Folio embeds, by its signature: TTF, OTF, WOFF
/// or WOFF2.
pub fn font_mime(bytes: &[u8]) -> Option<&'static str> {
    let signatures: [(&[u8], &str); 5] = [
        (b"\x00\x01\x00\x00", "font/ttf"),
        (b"true", "font/ttf"),
        (b"OTTO", "font/otf"),
        (b"wOFF", "font/woff"),
        (b"wOF2", "font/woff2"),
    ];
    signatures
        .iter()
        .find(|(magic, _)| bytes.starts_with(magic))
        .map(|(_, mime)| *mime)
}

const ENCRYPTION: &str = "META-INF/encryption.xml";
const IDPF: &str = "http://www.idpf.org/2008/embedding";
const ADOBE: &str = "http://ns.adobe.com/pdf/enc#RC";

/// What deobfuscates the fonts of a book.
#[derive(Debug, Default)]
pub struct Fonts {
    /// The IDPF key: the SHA-1 of the unique identifier.
    idpf: Option<[u8; 20]>,
    /// The Adobe key: the 16 bytes of the UUID identifier.
    adobe: Option<[u8; 16]>,
    /// The obfuscated fonts, by path, with their algorithm.
    obfuscated: HashMap<String, String>,
}

impl Fonts {
    /// The keys of the fonts of the book whose OPF is `opf`.
    pub fn keys(opf: &Element) -> Self {
        Self {
            idpf: unique_identifier(opf).map(|id| Sha1::digest(id.as_bytes()).into()),
            adobe: uuid_identifier(opf),
            obfuscated: HashMap::new(),
        }
    }

    /// Lists the obfuscated fonts the `encryption.xml` of `package` names.
    pub fn list_obfuscated(&mut self, package: &mut Package) {
        let encryption = optional_package_part(package, ENCRYPTION).ok().flatten();
        self.obfuscated = encryption.map(|e| obfuscated(&e)).unwrap_or_default();
    }

    /// The font at `path`, stored as `bytes`, deobfuscated; `None` when its
    /// key cannot be derived.
    pub fn plain(&self, path: &str, bytes: Vec<u8>) -> Option<Vec<u8>> {
        match self.obfuscated.get(path).map(String::as_str) {
            None => Some(bytes),
            Some(IDPF) => Some(xor(bytes, &self.idpf?, 1040)),
            Some(ADOBE) => Some(xor(bytes, &self.adobe?, 1024)),
            Some(_) => None,
        }
    }
}

/// The paths `encryption` lists, with their algorithm.
fn obfuscated(encryption: &Element) -> HashMap<String, String> {
    let entry = |data: &&Element| {
        let method = data.child("EncryptionMethod")?.attribute("Algorithm")?;
        let uri = data
            .descendants("CipherReference")
            .first()?
            .attribute("URI")?;
        Some((resolve("", uri)?, method.to_string()))
    };
    encryption
        .descendants("EncryptedData")
        .iter()
        .filter_map(entry)
        .collect()
}

/// The `dc:identifier` `package/@unique-identifier` points to, without
/// spaces, tabs and line breaks.
fn unique_identifier(opf: &Element) -> Option<String> {
    let id = opf.attribute("unique-identifier")?;
    let identifiers = opf.descendants("identifier");
    let identifier = identifiers.iter().find(|i| i.attribute("id") == Some(id))?;
    let text = identifier.text();
    Some(
        text.chars()
            .filter(|c| !matches!(c, ' ' | '\t' | '\r' | '\n'))
            .collect(),
    )
}

/// The 16 bytes of the `dc:identifier` that is a UUID: it starts with
/// `urn:uuid:` or has `opf:scheme="UUID"`.
fn uuid_identifier(opf: &Element) -> Option<[u8; 16]> {
    let identifiers = opf.descendants("identifier");
    let uuid = identifiers.iter().find_map(|identifier| {
        let text = identifier.text();
        let is_uuid = identifier
            .attribute("scheme")
            .is_some_and(|s| s.eq_ignore_ascii_case("UUID"));
        text.trim()
            .strip_prefix("urn:uuid:")
            .map(str::to_string)
            .or(is_uuid.then_some(text))
    })?;
    uuid::Uuid::try_parse(uuid.trim())
        .ok()
        .map(|uuid| uuid.into_bytes())
}

/// `bytes` with their first `length` bytes XORed with `key`, in a cycle.
fn xor(mut bytes: Vec<u8>, key: &[u8], length: usize) -> Vec<u8> {
    let cycle = key.iter().cycle();
    bytes
        .iter_mut()
        .take(length)
        .zip(cycle)
        .for_each(|(b, k)| *b ^= k);
    bytes
}
