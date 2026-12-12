//! The codepages of an RTF (spec 15, "Codificação"), as `encoding_rs`
//! encodings.

use encoding_rs::{Encoding, WINDOWS_1252};

/// The encoding of the Windows codepage `codepage`; one `encoding_rs` does
/// not know is Windows-1252.
pub fn codepage(codepage: i32) -> &'static Encoding {
    let label = match codepage {
        874 | 1250..=1258 => format!("windows-{codepage}"),
        932 => "shift_jis".into(),
        936 => "gbk".into(),
        949 => "euc-kr".into(),
        950 => "big5".into(),
        10000 => "macintosh".into(),
        _ => return WINDOWS_1252,
    };
    Encoding::for_label(label.as_bytes()).unwrap_or(WINDOWS_1252)
}

/// The encoding of the font charset `charset` (`\fcharsetN`); `None` for
/// 0, the codepage of the document, and for one Folio does not know.
pub fn charset(charset: i32) -> Option<&'static Encoding> {
    let page = match charset {
        2 => 1252,
        77 => 10000,
        128 => 932,
        129 => 949,
        134 => 936,
        136 => 950,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        _ => return None,
    };
    Some(codepage(page))
}

/// The character a named control word or symbol stands for.
pub fn named_character(name: &str) -> Option<char> {
    Some(match name {
        "~" => '\u{a0}',
        "_" => '\u{2011}',
        "emdash" => '\u{2014}',
        "endash" => '\u{2013}',
        "lquote" => '\u{2018}',
        "rquote" => '\u{2019}',
        "ldblquote" => '\u{201c}',
        "rdblquote" => '\u{201d}',
        "bullet" => '\u{2022}',
        "emspace" => '\u{2003}',
        "enspace" => '\u{2002}',
        _ => return None,
    })
}
