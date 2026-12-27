//! Tests of the library filters.

use jiff::Timestamp;
use jiff::tz::{TimeZone, offset};
use uuid::Uuid;

use super::super::{FilterCounts, ModifiedPeriod, ValueCount};
use super::*;
use crate::documents::index::document_format;
use crate::documents::{Document, Format};
use crate::model::Metadata;
use crate::paths::RelativePath;

fn document(path: &str, modified_at: i64) -> Document {
    let path = RelativePath::from_bytes(path).unwrap();
    let name = path.file_name().to_string_lossy().into_owned();
    Document {
        id: Uuid::nil(),
        format: document_format(path.file_name()).unwrap(),
        path,
        name,
        valid: true,
        protected: false,
        size: 1,
        modified_at,
        created_at: None,
    }
}

fn entry(path: &str, metadata: Metadata) -> Entry {
    Entry::new(document(path, 0), Some(metadata), None, None)
}

fn by(path: &str, author: &str) -> Entry {
    let metadata = Metadata {
        author: Some(author.into()),
        ..Metadata::default()
    };
    entry(path, metadata)
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

/// The names `query` finds, at the epoch in UTC.
fn found(entries: Vec<Entry>, query: &LibraryQuery) -> Vec<String> {
    let result = filter(&entries, query, 0, &TimeZone::UTC);
    let documents = result.documents.into_iter();
    documents.map(|document| document.name).collect()
}

#[test]
fn values_of_one_filter_add_up() {
    let entries = vec![
        by("ana.pdf", "Ana"),
        by("caio.pdf", "Caio"),
        by("bia.pdf", "Bia"),
        by("minuscula.pdf", "ana"),
        entry("sem autor.pdf", Metadata::default()),
    ];
    let query = LibraryQuery {
        authors: strings(&["Ana", "Bia"]),
        ..LibraryQuery::default()
    };
    assert_eq!(found(entries, &query), ["ana.pdf", "bia.pdf"]);
}

/// A document of Ana about networks, but for what the arguments change.
fn of(path: &str, author: &str, subject: &str) -> Entry {
    let metadata = Metadata {
        author: Some(author.into()),
        keywords: vec!["Grafos".into(), subject.into()],
        ..Metadata::default()
    };
    entry(path, metadata)
}

#[test]
fn different_filters_combine() {
    let entries = vec![
        of("Faculdade/serve.pdf", "Ana", "Redes"),
        of("Faculdade/autor.pdf", "Bia", "Redes"),
        of("Faculdade/assunto.pdf", "Ana", "Bancos"),
        of("Faculdade/formato.txt", "Ana", "Redes"),
        of("Trabalho/projeto.pdf", "Ana", "Redes"),
        of("raiz.pdf", "Ana", "Redes"),
    ];
    let query = LibraryQuery {
        authors: strings(&["Ana"]),
        subjects: strings(&["Redes"]),
        formats: vec![Format::Pdf],
        projects: strings(&["Faculdade"]),
        ..LibraryQuery::default()
    };
    assert_eq!(found(entries, &query), ["serve.pdf"]);
}

fn written_in(path: &str, language: &str) -> Entry {
    let mut metadata = Metadata::default();
    metadata.extra.insert("language".into(), language.into());
    entry(path, metadata)
}

#[test]
fn language_variants_are_one_value() {
    let entries = vec![
        written_in("curta.pdf", "pt"),
        written_in("brasil.pdf", "pt-BR"),
        written_in("sublinhado.pdf", "PT_br"),
        written_in("tres.pdf", "por"),
        written_in("ingles.pdf", "eng"),
        written_in("polones.pdf", "pol"),
        entry("sem idioma.pdf", Metadata::default()),
    ];
    let query = LibraryQuery {
        languages: strings(&["pt"]),
        ..LibraryQuery::default()
    };
    assert_eq!(
        found(entries, &query),
        ["curta.pdf", "brasil.pdf", "sublinhado.pdf", "tres.pdf"]
    );
}

/// The instant `text` names, in ms UTC.
fn at(text: &str) -> i64 {
    text.parse::<Timestamp>().unwrap().as_millisecond()
}

fn dated(path: &str, document_date: Option<&str>, modified: &str) -> Entry {
    let metadata = Metadata {
        created_at: document_date.map(at),
        ..Metadata::default()
    };
    Entry::new(document(path, at(modified)), Some(metadata), None, None)
}

#[test]
fn year_comes_from_the_document_date_or_the_modification() {
    let new_year = Some("2020-01-01T00:00:00Z");
    let entries = vec![
        dated("declarada.pdf", new_year, "2024-06-01T12:00:00Z"),
        dated(
            "outra.pdf",
            Some("2019-06-01T12:00:00Z"),
            "2020-06-01T12:00:00Z",
        ),
        dated("sem data.pdf", None, "2021-01-01T02:00:00Z"),
        dated("velha.pdf", None, "2019-06-01T12:00:00Z"),
    ];
    let query = LibraryQuery {
        year_from: Some(2020),
        year_to: Some(2020),
        ..LibraryQuery::default()
    };
    let west = TimeZone::fixed(offset(-3));
    let result = filter(&entries, &query, 0, &west);
    let names: Vec<_> = result.documents.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["declarada.pdf", "sem data.pdf"]);
}

#[test]
fn year_range_is_inclusive_and_each_end_is_optional() {
    let between = |year_from, year_to| {
        let of = |path, date| dated(path, Some(date), "2030-01-01T00:00:00Z");
        let entries = vec![
            of("2018.pdf", "2018-12-31T23:59:59Z"),
            of("2019.pdf", "2019-01-01T00:00:00Z"),
            of("2021.pdf", "2021-12-31T23:59:59Z"),
            of("2022.pdf", "2022-01-01T00:00:00Z"),
        ];
        let query = LibraryQuery {
            year_from,
            year_to,
            ..LibraryQuery::default()
        };
        found(entries, &query)
    };
    assert_eq!(between(Some(2019), Some(2021)), ["2019.pdf", "2021.pdf"]);
    assert_eq!(between(Some(2021), None), ["2021.pdf", "2022.pdf"]);
    assert_eq!(between(None, Some(2019)), ["2018.pdf", "2019.pdf"]);
}

fn modified(path: &str, instant: &str) -> Entry {
    Entry::new(document(path, at(instant)), None, None, None)
}

/// Files on both sides of every edge of the periods, three hours west of
/// Greenwich, where the last day of 2024 is still going on.
fn around_the_edges() -> Vec<Entry> {
    vec![
        modified("futuro.pdf", "2025-03-01T12:00:00Z"),
        modified("hoje.pdf", "2024-12-31T03:00:00Z"),
        modified("setimo dia.pdf", "2024-12-25T03:00:00Z"),
        modified("oitavo dia.pdf", "2024-12-25T02:59:59Z"),
        modified("trigesimo dia.pdf", "2024-12-02T03:00:00Z"),
        modified("trigesimo primeiro.pdf", "2024-12-02T02:59:59Z"),
        modified("primeiro do ano.pdf", "2024-01-01T03:00:00Z"),
        modified("ano anterior.pdf", "2024-01-01T02:59:59Z"),
    ]
}

/// What `period` keeps at 22:00 of 2024-12-31 local time, already 2025 in UTC.
fn modified_in(period: ModifiedPeriod) -> Vec<String> {
    let query = LibraryQuery {
        modified: period,
        ..LibraryQuery::default()
    };
    let west = TimeZone::fixed(offset(-3));
    let now = at("2025-01-01T01:00:00Z");
    let result = filter(&around_the_edges(), &query, now, &west);
    let documents = result.documents.into_iter();
    documents.map(|document| document.name).collect()
}

const LAST_7_DAYS: [&str; 3] = ["futuro.pdf", "hoje.pdf", "setimo dia.pdf"];
const LAST_30_DAYS: [&str; 5] = [
    "futuro.pdf",
    "hoje.pdf",
    "setimo dia.pdf",
    "oitavo dia.pdf",
    "trigesimo dia.pdf",
];
const THIS_YEAR: [&str; 6] = [
    "hoje.pdf",
    "setimo dia.pdf",
    "oitavo dia.pdf",
    "trigesimo dia.pdf",
    "trigesimo primeiro.pdf",
    "primeiro do ano.pdf",
];

#[test]
fn modified_period_follows_the_clock_in_local_time() {
    assert_eq!(modified_in(ModifiedPeriod::Last7Days), LAST_7_DAYS);
    assert_eq!(modified_in(ModifiedPeriod::Last30Days), LAST_30_DAYS);
    assert_eq!(modified_in(ModifiedPeriod::ThisYear), THIS_YEAR);
    let earlier = modified_in(ModifiedPeriod::EarlierYears);
    assert_eq!(earlier, ["ano anterior.pdf"]);
}

#[test]
fn modified_period_combines_with_the_years() {
    let old = Some("2019-05-01T00:00:00Z");
    let entries = vec![
        dated("antigo mexido.pdf", old, "2024-12-30T12:00:00Z"),
        dated("antigo parado.pdf", old, "2020-01-01T12:00:00Z"),
        dated("novo mexido.pdf", None, "2024-12-30T12:00:00Z"),
    ];
    let query = LibraryQuery {
        year_to: Some(2019),
        modified: ModifiedPeriod::Last7Days,
        ..LibraryQuery::default()
    };
    let now = at("2024-12-31T12:00:00Z");
    let result = filter(&entries, &query, now, &TimeZone::UTC);
    let names: Vec<_> = result.documents.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["antigo mexido.pdf"]);
}

/// Each document lacks some of the data the filters look at.
fn lacking_data() -> Vec<Entry> {
    let complete = Metadata {
        author: Some("Ana".into()),
        subject: Some("Redes".into()),
        ..Metadata::default()
    };
    vec![
        entry("Faculdade/completo.pdf", complete),
        entry("vazio.pdf", Metadata::default()),
        written_in("Faculdade/idioma.pdf", "pt"),
        by("Faculdade/autor.pdf", "Bia"),
    ]
}

/// What asking the filter picked by `choose` for the empty value finds.
fn found_lacking(choose: fn(&mut LibraryQuery) -> &mut Vec<String>) -> Vec<String> {
    let mut query = LibraryQuery::default();
    *choose(&mut query) = strings(&[""]);
    found(lacking_data(), &query)
}

#[test]
fn an_empty_value_finds_documents_without_that_data() {
    let authors = found_lacking(|query| &mut query.authors);
    assert_eq!(authors, ["vazio.pdf", "idioma.pdf"]);
    let subjects = found_lacking(|query| &mut query.subjects);
    assert_eq!(subjects, ["vazio.pdf", "idioma.pdf", "autor.pdf"]);
    let languages = found_lacking(|query| &mut query.languages);
    assert_eq!(languages, ["completo.pdf", "vazio.pdf", "autor.pdf"]);
    let projects = found_lacking(|query| &mut query.projects);
    assert_eq!(projects, ["vazio.pdf"]);
}

/// A PDF about networks by Ana, in Portuguese, but for what the arguments
/// change; a blank one leaves the data out.
fn counted(path: &str, author: &str, subjects: &[&str], language: &str) -> Entry {
    let mut metadata = Metadata {
        author: Some(author.into()),
        keywords: strings(subjects),
        ..Metadata::default()
    };
    metadata.extra.insert("language".into(), language.into());
    entry(path, metadata)
}

/// Out of the years of the query of the counts.
fn too_old() -> Entry {
    let metadata = Metadata {
        author: Some("Ana".into()),
        keywords: strings(&["Redes"]),
        created_at: Some(at("1960-01-01T00:00:00Z")),
        ..Metadata::default()
    };
    entry("grafos velho.pdf", metadata)
}

/// Documents that each fail a different part of the query of the counts.
fn to_count() -> Vec<Entry> {
    let both = &["Redes", "Grafos"];
    let networks = &["Redes"];
    vec![
        counted("Faculdade/grafos a.pdf", "Ana", both, "pt-BR"),
        counted("grafos sem idioma.pdf", "Ana", networks, ""),
        counted("Faculdade/grafos de bia.pdf", "Bia", networks, "en"),
        counted("grafos sem autor.pdf", "", networks, "en"),
        counted("Trabalho/grafos bancos.pdf", "Ana", &["Bancos"], "en"),
        counted("grafos sem assunto.pdf", "Ana", &[], "en"),
        counted("Faculdade/grafos texto.txt", "Ana", networks, "pt"),
        counted("duas falhas grafos.txt", "Caio", networks, "es"),
        counted("outro.pdf", "Ana", networks, "fr"),
        too_old(),
    ]
}

fn query_of_the_counts() -> LibraryQuery {
    LibraryQuery {
        text: "grafos".into(),
        authors: strings(&["Ana"]),
        subjects: strings(&["Redes"]),
        formats: vec![Format::Pdf],
        year_from: Some(1970),
        ..LibraryQuery::default()
    }
}

fn counts<T: Clone>(values: &[(T, usize)]) -> Vec<ValueCount<T>> {
    let values = values.iter().cloned();
    values
        .map(|(value, count)| ValueCount { value, count })
        .collect()
}

fn texts(values: &[(&str, usize)]) -> Vec<ValueCount<String>> {
    let owned: Vec<_> = values.iter().map(|(v, n)| (v.to_string(), *n)).collect();
    counts(&owned)
}

#[test]
fn counts_of_a_filter_use_the_other_filters_and_the_text() {
    let result = filter(&to_count(), &query_of_the_counts(), 0, &TimeZone::UTC);
    let expected = FilterCounts {
        authors: texts(&[("", 1), ("Ana", 2), ("Bia", 1)]),
        subjects: texts(&[("", 1), ("Bancos", 1), ("Grafos", 1), ("Redes", 2)]),
        languages: texts(&[("", 1), ("pt", 1)]),
        formats: counts(&[(Format::Pdf, 2), (Format::Txt, 1)]),
        projects: texts(&[("", 1), ("Faculdade", 1)]),
    };
    assert_eq!(result.counts, expected);
}

#[test]
fn a_chosen_value_stays_with_a_zero_count() {
    let entries = vec![counted("Faculdade/redes.pdf", "Ana", &["Redes"], "pt")];
    let query = LibraryQuery {
        authors: strings(&["Zeca"]),
        subjects: strings(&["Bancos"]),
        languages: strings(&["fr"]),
        formats: vec![Format::Epub],
        projects: strings(&[""]),
        ..LibraryQuery::default()
    };
    let result = filter(&entries, &query, 0, &TimeZone::UTC);
    let expected = FilterCounts {
        authors: texts(&[("Zeca", 0)]),
        subjects: texts(&[("Bancos", 0)]),
        languages: texts(&[("fr", 0)]),
        formats: counts(&[(Format::Epub, 0)]),
        projects: texts(&[("", 0)]),
    };
    assert_eq!(result.counts, expected);
    assert_eq!(result.documents, []);
}

fn undetermined_languages() -> Vec<Entry> {
    vec![
        written_in("und.epub", "und"),
        written_in("und com escrita.epub", "UND-Latn"),
        written_in("portugues.epub", "pt"),
    ]
}

#[test]
fn an_undetermined_language_counts_as_no_language() {
    let query = LibraryQuery {
        languages: strings(&[""]),
        ..LibraryQuery::default()
    };
    let result = filter(&undetermined_languages(), &query, 0, &TimeZone::UTC);
    let names: Vec<_> = result.documents.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["und.epub", "und com escrita.epub"]);
    let expected = FilterCounts {
        authors: texts(&[("", 2)]),
        subjects: texts(&[("", 2)]),
        languages: texts(&[("", 2), ("pt", 1)]),
        formats: counts(&[(Format::Epub, 2)]),
        projects: texts(&[("", 2)]),
    };
    assert_eq!(result.counts, expected);
}

#[test]
fn a_year_out_of_the_calendar_finds_nothing_without_an_error() {
    let listed = |json: &str| {
        let query = serde_json::from_str::<LibraryQuery>(json).unwrap();
        let of = |path| dated(path, None, "2024-06-01T12:00:00Z");
        found(vec![of("a.pdf"), of("b.pdf")], &query)
    };
    assert_eq!(listed(r#"{"yearFrom": 99999}"#), Vec::<String>::new());
    assert_eq!(listed(r#"{"yearTo": 99999}"#), ["a.pdf", "b.pdf"]);
}
