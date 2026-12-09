//! The text encoding of a table, decided by its first bytes (spec 12,
//! "Decodificação").

/// How the bytes of a table file become text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub enum TableEncoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    Windows1252,
}

impl TableEncoding {
    /// The encoding of the bytes the parser reads: UTF-16 is converted to
    /// UTF-8 on the way.
    pub fn as_read(self) -> Self {
        match self {
            Self::Utf16Le | Self::Utf16Be => Self::Utf8,
            other => other,
        }
    }
}

/// The encoding of a file that starts with `head`, and the length of its
/// byte order mark.
pub fn detect(head: &[u8]) -> (TableEncoding, usize) {
    match head {
        [0xef, 0xbb, 0xbf, ..] => (TableEncoding::Utf8, 3),
        [0xff, 0xfe, ..] => (TableEncoding::Utf16Le, 2),
        [0xfe, 0xff, ..] => (TableEncoding::Utf16Be, 2),
        _ if is_utf8_start(head) => (TableEncoding::Utf8, 0),
        _ => (TableEncoding::Windows1252, 0),
    }
}

/// Whether `head` is UTF-8, allowing a character cut by its end.
fn is_utf8_start(head: &[u8]) -> bool {
    match std::str::from_utf8(head) {
        Ok(_) => true,
        Err(error) => error.error_len().is_none(),
    }
}

/// `bytes` as text in `encoding`; an invalid byte becomes `\u{fffd}`.
pub fn decode(encoding: TableEncoding, bytes: &[u8]) -> String {
    let codec = match encoding {
        TableEncoding::Utf8 => encoding_rs::UTF_8,
        TableEncoding::Utf16Le => encoding_rs::UTF_16LE,
        TableEncoding::Utf16Be => encoding_rs::UTF_16BE,
        TableEncoding::Windows1252 => encoding_rs::WINDOWS_1252,
    };
    codec.decode_without_bom_handling(bytes).0.into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf8_without_bom() {
        let bytes = "olá,mundo".as_bytes();

        let (encoding, bom) = detect(bytes);

        assert_eq!((encoding, bom), (TableEncoding::Utf8, 0));
        assert_eq!(decode(encoding, bytes), "olá,mundo");
    }

    #[test]
    fn strips_utf8_bom() {
        let bytes = b"\xef\xbb\xbfa,b";

        let (encoding, bom) = detect(bytes);

        assert_eq!((encoding, bom), (TableEncoding::Utf8, 3));
    }

    #[test]
    fn decodes_utf16_le_with_bom() {
        let bytes = b"\xff\xfea\0,\0\xe9\0";

        let (encoding, bom) = detect(bytes);

        assert_eq!((encoding, bom), (TableEncoding::Utf16Le, 2));
        assert_eq!(decode(encoding, &bytes[bom..]), "a,é");
    }

    #[test]
    fn decodes_utf16_be_with_bom() {
        let bytes = b"\xfe\xff\0a\0,\0\xe9";

        let (encoding, bom) = detect(bytes);

        assert_eq!((encoding, bom), (TableEncoding::Utf16Be, 2));
        assert_eq!(decode(encoding, &bytes[bom..]), "a,é");
    }

    #[test]
    fn falls_back_to_windows_1252_when_bytes_are_not_utf8() {
        let bytes = b"caf\xe9,a\n";

        let (encoding, _) = detect(bytes);

        assert_eq!(encoding, TableEncoding::Windows1252);
        assert_eq!(decode(encoding, bytes), "café,a\n");
    }

    #[test]
    fn utf8_sequence_cut_at_the_end_of_the_head_is_still_utf8() {
        let bytes = &"aé".as_bytes()[..2];

        let (encoding, _) = detect(bytes);

        assert_eq!(encoding, TableEncoding::Utf8);
    }
}
