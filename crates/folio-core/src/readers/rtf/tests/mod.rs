use super::{read_rtf, read_rtf_metadata};
use crate::model::{Block, Inline, Metadata};
use crate::readers::ReadError;

/// The blocks of the RTF `rtf`.
fn blocks(rtf: &str) -> Vec<Block> {
    read_rtf(rtf.as_bytes()).unwrap().blocks
}

/// A heading of `level` with the plain text `text`.
fn heading(level: u8, text: &str) -> Block {
    Block::Heading {
        level,
        content: vec![Inline::Text(text.into())],
    }
}

/// A list of `items`.
fn list(ordered: bool, items: Vec<Vec<Block>>) -> Block {
    Block::List { ordered, items }
}

/// A paragraph of the plain text `text`.
fn paragraph(text: &str) -> Block {
    Block::Paragraph(vec![Inline::Text(text.into())])
}

#[test]
fn control_word_consumes_one_trailing_space() {
    assert_eq!(blocks(r"{\rtf1\ansi\deff0  dois}"), [paragraph(" dois")]);
}

#[test]
fn source_line_breaks_are_not_text() {
    assert_eq!(
        blocks("{\\rtf1 li\r\nnha\nque\rbra}"),
        [paragraph("linhaquebra")]
    );
}

#[test]
fn escaped_braces_and_backslash_are_text() {
    assert_eq!(blocks(r"{\rtf1 a\{b\}c\\d}"), [paragraph(r"a{b}c\d")]);
}

/// An RTF whose text sits `depth` groups deep, `{\rtf1` counted.
fn nested(depth: usize) -> String {
    format!(
        r"{{\rtf1{}x{}}}",
        "{".repeat(depth - 1),
        "}".repeat(depth - 1)
    )
}

#[test]
fn group_nesting_past_256_levels_is_read_failed() {
    let deepest = read_rtf(nested(256).as_bytes()).map(|model| model.blocks);
    let past = read_rtf(nested(257).as_bytes());

    assert_eq!(deepest, Ok(vec![paragraph("x")]));
    assert!(matches!(past, Err(ReadError::Failed(_))));
}

#[test]
fn hundred_thousand_nested_groups_fail_without_overflowing_the_stack() {
    let result = read_rtf(nested(100_000).as_bytes());

    assert!(matches!(result, Err(ReadError::Failed(_))));
}

#[test]
fn unmatched_closing_brace_is_ignored() {
    assert_eq!(blocks(r"{\rtf1 a}}}b}"), [paragraph("ab")]);
}

#[test]
fn truncated_rtf_with_open_groups_is_read_to_the_end() {
    assert_eq!(
        blocks(r"{\rtf1 a{\par b{c"),
        [paragraph("a"), paragraph("bc")]
    );
}

#[test]
fn bin_bytes_are_binary_data_not_text() {
    assert_eq!(blocks(r"{\rtf1 a\bin4 x{\yb}"), [paragraph("ab")]);
}

#[test]
fn bin_negative_or_past_the_end_is_read_failed() {
    let negative = read_rtf(br"{\rtf1 a\bin-1 x}");
    let past = read_rtf(br"{\rtf1 a\bin99 x}");

    assert!(matches!(negative, Err(ReadError::Failed(_))));
    assert!(matches!(past, Err(ReadError::Failed(_))));
}

#[test]
fn hex_escape_uses_cp1252_by_default() {
    assert_eq!(blocks(r"{\rtf1\ansi caf\'e9 \'80}"), [paragraph("café €")]);
}

#[test]
fn ansicpg_selects_the_document_codepage() {
    assert_eq!(
        blocks(r"{\rtf1\ansi\ansicpg1251 \'e0\'e1}"),
        [paragraph("аб")]
    );
}

#[test]
fn mac_dos_and_unknown_codepages_fall_back() {
    let mac = blocks(r"{\rtf1\mac \'8e}");
    let dos = blocks(r"{\rtf1\pc \'e9}");
    let unknown = blocks(r"{\rtf1\ansi\ansicpg437 \'e9}");

    assert_eq!(mac, [paragraph("é")]);
    assert_eq!(dos, [paragraph("é")]);
    assert_eq!(unknown, [paragraph("é")]);
}

#[test]
fn font_charset_overrides_the_document_codepage() {
    let fonts = r"{\fonttbl{\f0 Times;}{\f1\fcharset204 Arial;}{\f2\fcharset161 Greek;}}";

    let blocks = blocks(&format!(r"{{\rtf1\ansi{fonts}\f1 \'e0\f2 \'e1\f0 \'e9}}"));

    assert_eq!(blocks, [paragraph("аαé")]);
}

#[test]
fn double_byte_hex_run_is_not_split() {
    let fonts = r"{\fonttbl{\f0\fcharset128 MS Mincho;}}";

    let blocks = blocks(&format!(r"{{\rtf1\ansi{fonts}\f0 \'82\'a0\'82\'a2}}"));

    assert_eq!(blocks, [paragraph("あい")]);
}

#[test]
fn raw_8bit_bytes_decode_like_hex_escapes() {
    let rtf = b"{\\rtf1\\ansi\\ansicpg1251 \xe0\xe1}";

    assert_eq!(read_rtf(rtf).unwrap().blocks, [paragraph("аб")]);
}

#[test]
fn invalid_byte_becomes_replacement_character() {
    let fonts = r"{\fonttbl{\f0\fcharset128 MS Mincho;}}";

    let blocks = blocks(&format!(r"{{\rtf1\ansi{fonts}\f0 a\'82}}"));

    assert_eq!(blocks, [paragraph("a\u{FFFD}")]);
}

#[test]
fn unicode_escape_skips_uc_fallback_characters() {
    let one = blocks(r"{\rtf1 a\u233?b\u8364\'80c}");
    let two = blocks(r"{\rtf1\uc2 a\u233 xyb}");

    assert_eq!(one, [paragraph("a\u{e9}b\u{20ac}c")]);
    assert_eq!(two, [paragraph("aéb")]);
}

#[test]
fn negative_unicode_and_surrogate_pair_become_one_character() {
    let negative = blocks(r"{\rtf1 \u-3913?}");
    let pair = blocks(r"{\rtf1 \u-10179?\u-8701?}");

    assert_eq!(negative, [paragraph("\u{F0B7}")]);
    assert_eq!(pair, [paragraph("\u{1F603}")]);
}

#[test]
fn uc_fallback_skip_stops_at_the_group_end() {
    assert_eq!(blocks(r"{\rtf1 {\uc3 a\u233}bc}"), [paragraph("a\u{e9}bc")]);
}

#[test]
fn huge_or_negative_uc_counts_as_one_without_allocating() {
    let huge = blocks(r"{\rtf1\uc999999999 \u233?ab}");
    let negative = blocks(r"{\rtf1\uc-1 \u233?ab}");

    assert_eq!(huge, [paragraph("\u{e9}ab")]);
    assert_eq!(negative, [paragraph("\u{e9}ab")]);
}

#[test]
fn named_symbols_become_their_characters() {
    let rtf = r"{\rtf1 a\~b\_c\-d\emdash\endash\lquote\rquote\ldblquote\rdblquote\bullet\emspace\enspace}";

    let expected = "a\u{a0}b\u{2011}cd\u{2014}\u{2013}\u{2018}\u{2019}\u{201c}\u{201d}\u{2022}\u{2003}\u{2002}";
    assert_eq!(blocks(rtf), [paragraph(expected)]);
}

#[test]
fn upr_uses_the_unicode_version() {
    let rtf = r"{\rtf1 a{\upr{caf\'e9 ansi}{\*\ud{caf\u233? unicode}}}b}";

    assert_eq!(blocks(rtf), [paragraph("acaf\u{e9} unicodeb")]);
}

#[test]
fn tables_header_footer_and_footnote_are_not_text() {
    let groups = [
        r"{\colortbl;\red255\green0\blue0;}",
        r"{\stylesheet{\s0 Normal;}}",
        r"{\header cabe}",
        r"{\headerl cabe}",
        r"{\footerf rod}",
        r"{\footnote nota}",
        r"{\annotation anot}",
    ];

    let rtf = format!(r"{{\rtf1 a{}b}}", groups.concat());

    assert_eq!(blocks(&rtf), [paragraph("ab")]);
}

#[test]
fn unknown_starred_destination_is_skipped() {
    assert_eq!(
        blocks(r"{\rtf1 a{\*\generator Word {x}}b}"),
        [paragraph("ab")]
    );
}

#[test]
fn ole_object_shows_only_its_result() {
    let object = r"{\object\objemb{\*\objclass Excel}{\objdata 01020304}{\result{\pict\wmetafile8 ab}tabela}}";

    assert_eq!(
        blocks(&format!(r"{{\rtf1 a{object}b}}")),
        [paragraph("atabelab")]
    );
}

mod info;
mod model;
