use super::*;

/// An RTF whose `\info` group has `fields`.
fn with_info(fields: &str) -> Vec<u8> {
    format!(r"{{\rtf1\ansi{{\info{fields}}}texto\par}}").into_bytes()
}

#[test]
fn info_fields_become_metadata() {
    let fields = concat!(
        r"{\title Rela\'e7\'e3o}{\author Ana}{\subject Vendas}{\keywords a, b; c}",
        r"{\doccomm Nota}{\company ACME}{\nofpages3}",
        r"{\creatim\yr2024\mo3\dy5\hr10\min30}{\revtim\yr2024\mo3\dy6\hr8\min0\sec15}",
    );

    let metadata = read_rtf_metadata(&with_info(fields)).unwrap();

    assert_eq!(metadata.title.as_deref(), Some("Relação"));
    assert_eq!(metadata.author.as_deref(), Some("Ana"));
    assert_eq!(metadata.subject.as_deref(), Some("Vendas"));
    assert_eq!(metadata.keywords, ["a", "b", "c"]);
    assert_eq!(metadata.created_at, Some(1_709_634_600_000));
    assert_eq!(metadata.modified_at, Some(1_709_712_015_000));
    assert_eq!(metadata.pages, Some(3));
    assert_eq!(metadata.extra["comments"], "Nota");
    assert_eq!(metadata.extra["company"], "ACME");
}

#[test]
fn empty_info_fields_are_ignored() {
    let metadata =
        read_rtf_metadata(&with_info(r"{\title  }{\author}{\keywords ;, }{\company }")).unwrap();

    assert_eq!(metadata, Metadata::default());
}

#[test]
fn rtf_without_info_has_no_metadata() {
    let metadata = read_rtf_metadata(br"{\rtf1 texto\par}").unwrap();

    assert_eq!(metadata, Metadata::default());
}

#[test]
fn metadata_reading_stops_at_the_end_of_info() {
    let mut rtf = with_info(r"{\title T}");
    rtf.truncate(rtf.len() - 1);
    rtf.extend_from_slice(nested(300).as_bytes());

    let metadata = read_rtf_metadata(&rtf).unwrap();

    assert_eq!(metadata.title.as_deref(), Some("T"));
}

#[test]
fn info_field_written_twice_by_upr_is_read_once() {
    let fields = r"{\upr{\title Rela\'e7\'e3o}{\*\ud{\title Rela\u231?\u227?o}}}";

    let metadata = read_rtf_metadata(&with_info(fields)).unwrap();

    assert_eq!(metadata.title.as_deref(), Some("Relação"));
}
