//! The text of the library search (spec 17, "Pesquisa e filtros"), over the
//! list already built.

use std::collections::BTreeMap;

use super::document::{Entry, Listed};
use super::language::primary_language;
use super::{LibraryQuery, LibraryScope};
use crate::search::normalize_name;

/// The documents of `entries` that hold the text of `query`, in the same order.
pub(super) fn search<E: Listed>(
    entries: impl IntoIterator<Item = E>,
    query: &LibraryQuery,
) -> Vec<E::Document> {
    let text = normalize_name(&query.text);
    let words: Vec<&str> = text.split_whitespace().collect();
    let entries = entries.into_iter();
    if words.is_empty() {
        return entries.map(Listed::into_document).collect();
    }
    let found = entries.filter(|entry| {
        let fields = searched(entry.entry(), query);
        holds(&fields, &words)
    });
    found.map(Listed::into_document).collect()
}

/// The fields the scope of `query` looks the text in, normalized.
fn searched(entry: &Entry, query: &LibraryQuery) -> Vec<String> {
    let document = &entry.document;
    let names = [&document.title, &document.name].into_iter();
    let language = document.language.as_deref();
    let fields: Vec<&str> = match query.scope {
        LibraryScope::Title => names.map(String::as_str).collect(),
        LibraryScope::Author => document.author.as_deref().into_iter().collect(),
        LibraryScope::Description => entry.description.iter().map(String::as_str).collect(),
        LibraryScope::Publisher => entry.publisher.as_deref().into_iter().collect(),
        LibraryScope::Language => language
            .map(|declared| language_name(declared, &query.language_names))
            .into_iter()
            .collect(),
        LibraryScope::Subject => document.subjects.iter().map(String::as_str).collect(),
        LibraryScope::All => names
            .chain(&document.author)
            .chain(&document.subjects)
            .map(String::as_str)
            .collect(),
    };
    fields.into_iter().map(normalize_name).collect()
}

/// The interface's name for the `declared` language; without one, what the
/// file declares.
fn language_name<'a>(declared: &'a str, names: &'a BTreeMap<String, String>) -> &'a str {
    let name = names.get(&primary_language(declared));
    name.map_or(declared, String::as_str)
}

/// Whether every word is in some of `fields`.
fn holds(fields: &[String], words: &[&str]) -> bool {
    words
        .iter()
        .all(|word| fields.iter().any(|field| field.contains(word)))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use uuid::Uuid;

    use super::super::ModifiedPeriod;
    use super::*;
    use crate::documents::Document;
    use crate::documents::index::document_format;
    use crate::model::Metadata;
    use crate::paths::RelativePath;

    fn entry(name: &str, metadata: Metadata) -> Entry {
        Entry::new(document(name), Some(metadata), None, None)
    }

    fn document(name: &str) -> Document {
        let path = RelativePath::from_bytes(name).unwrap();
        Document {
            id: Uuid::nil(),
            format: document_format(path.file_name()).unwrap(),
            path,
            name: name.into(),
            valid: true,
            protected: false,
            size: 1,
            modified_at: 0,
            created_at: None,
        }
    }

    fn named(name: &str) -> Entry {
        entry(name, Metadata::default())
    }

    fn text(text: &str) -> LibraryQuery {
        LibraryQuery {
            text: text.into(),
            ..LibraryQuery::default()
        }
    }

    fn found(entries: Vec<Entry>, query: &LibraryQuery) -> Vec<String> {
        let documents = search(entries, query).into_iter();
        documents.map(|document| document.name).collect()
    }

    #[test]
    fn every_word_must_appear_in_any_order() {
        let entries = vec![
            named("redes de computadores.pdf"),
            named("redes.pdf"),
            named("computadores e redes.pdf"),
        ];
        assert_eq!(
            found(entries, &text("comput redes")),
            ["redes de computadores.pdf", "computadores e redes.pdf"]
        );
    }

    #[test]
    fn text_ignores_accents_and_case() {
        let entries = vec![
            named("Sistemas Distribuídos.pdf"),
            named("redes.pdf"),
            named("SISTEMAS DISTRIBUIDOS.txt"),
        ];
        assert_eq!(
            found(entries, &text("sistemas DISTRIBUÍDOS")),
            ["Sistemas Distribuídos.pdf", "SISTEMAS DISTRIBUIDOS.txt"]
        );
    }

    fn titled(name: &str, title: &str) -> Entry {
        let metadata = Metadata {
            title: Some(title.into()),
            ..Metadata::default()
        };
        entry(name, metadata)
    }

    fn by(name: &str, author: &str) -> Entry {
        let metadata = Metadata {
            author: Some(author.into()),
            ..Metadata::default()
        };
        entry(name, metadata)
    }

    fn about(name: &str, subject: &str) -> Entry {
        let metadata = Metadata {
            subject: Some(subject.into()),
            ..Metadata::default()
        };
        entry(name, metadata)
    }

    fn with_extra(name: &str, key: &str, value: &str) -> Entry {
        let mut metadata = Metadata::default();
        metadata.extra.insert(key.into(), value.into());
        entry(name, metadata)
    }

    #[test]
    fn scope_all_searches_title_name_author_and_subjects() {
        let spread = Metadata {
            author: Some("Ana".into()),
            keywords: vec!["grafos".into()],
            ..Metadata::default()
        };
        let entries = vec![
            titled("a.pdf", "Grafos de Ana"),
            named("grafos ana.pdf"),
            by("b.pdf", "Ana dos Grafos"),
            about("c.pdf", "grafos, por Ana"),
            entry("grafos.pdf", spread),
            with_extra("ana.pdf", "description", "grafos"),
        ];
        assert_eq!(
            found(entries, &text("grafos ana")),
            ["a.pdf", "grafos ana.pdf", "b.pdf", "c.pdf", "grafos.pdf"]
        );
    }

    fn in_scope(scope: LibraryScope, words: &str) -> LibraryQuery {
        LibraryQuery {
            scope,
            ..text(words)
        }
    }

    #[test]
    fn scope_author_does_not_match_the_subject() {
        let entries = vec![
            about("assunto.pdf", "Tanenbaum"),
            by("autor.pdf", "Andrew Tanenbaum"),
            named("tanenbaum.pdf"),
        ];
        assert_eq!(
            found(entries, &in_scope(LibraryScope::Author, "tanenbaum")),
            ["autor.pdf"]
        );
    }

    #[test]
    fn scope_title_also_matches_the_file_name() {
        let entries = vec![
            titled("a.pdf", "Cálculo"),
            named("calculo.pdf"),
            by("autor.pdf", "Cálculo"),
            about("assunto.pdf", "Cálculo"),
        ];
        assert_eq!(
            found(entries, &in_scope(LibraryScope::Title, "calculo")),
            ["a.pdf", "calculo.pdf"]
        );
    }

    fn described_edited_and_translated() -> Vec<Entry> {
        vec![
            with_extra("descrita.epub", "description", "Aurora"),
            with_extra("comentada.docx", "comments", "Aurora"),
            with_extra("comentada.xlsx", "comments", "Aurora"),
            with_extra("comentada.odt", "comments", "Aurora"),
            with_extra("comentada.ods", "comments", "Aurora"),
            with_extra("comentada.md", "comments", "Aurora"),
            with_extra("editada.epub", "publisher", "Aurora"),
            with_extra("brasileiro.epub", "language", "pt-BR"),
            with_extra("klingon.epub", "language", "tlh"),
            named("aurora português tlh.pdf"),
        ]
    }

    /// What `words` find in `scope`, the interface naming `pt`.
    fn found_in(scope: LibraryScope, words: &str) -> Vec<String> {
        let query = LibraryQuery {
            language_names: BTreeMap::from([("pt".into(), "Português".into())]),
            ..in_scope(scope, words)
        };
        found(described_edited_and_translated(), &query)
    }

    #[test]
    fn scopes_description_publisher_and_language_match_their_fields() {
        let described = [
            "descrita.epub",
            "comentada.docx",
            "comentada.xlsx",
            "comentada.odt",
            "comentada.ods",
        ];
        assert_eq!(found_in(LibraryScope::Description, "aurora"), described);
        let edited = found_in(LibraryScope::Publisher, "aurora");
        assert_eq!(edited, ["editada.epub"]);
        let portuguese = found_in(LibraryScope::Language, "portugues");
        assert_eq!(portuguese, ["brasileiro.epub"]);
        let undeclared = found_in(LibraryScope::Language, "tlh");
        assert_eq!(undeclared, ["klingon.epub"]);
    }

    /// A document whose cache still holds what was read while it was open.
    fn cached(name: &str, valid: bool, protected: bool) -> Entry {
        let doc = Document {
            valid,
            protected,
            ..document(name)
        };
        let mut metadata = Metadata::default();
        for key in ["description", "publisher"] {
            metadata.extra.insert(key.into(), "Aurora".into());
        }
        Entry::new(doc, Some(metadata), None, None)
    }

    #[test]
    fn a_protected_document_is_not_found_by_an_old_description() {
        let find = |scope| {
            let entries = vec![
                cached("protegido.pdf", true, true),
                cached("invalido.pdf", false, false),
                cached("aberto.pdf", true, false),
            ];
            found(entries, &in_scope(scope, "aurora"))
        };
        assert_eq!(find(LibraryScope::Description), ["aberto.pdf"]);
        assert_eq!(find(LibraryScope::Publisher), ["aberto.pdf"]);
    }

    #[test]
    fn scope_subject_does_not_match_the_author() {
        let entries = vec![
            titled("titulo.pdf", "Redes"),
            named("redes.pdf"),
            by("autor.pdf", "Redes"),
            about("assunto.pdf", "Redes"),
        ];
        assert_eq!(
            found(entries, &in_scope(LibraryScope::Subject, "redes")),
            ["assunto.pdf"]
        );
    }

    #[test]
    fn blank_text_lists_everything() {
        for blank in ["", "  \t "] {
            let entries = vec![named("b.pdf"), named("a.pdf"), named("c.pdf")];
            assert_eq!(
                found(entries, &in_scope(LibraryScope::Publisher, blank)),
                ["b.pdf", "a.pdf", "c.pdf"]
            );
        }
    }

    /// The query of `{}`, field by field.
    fn blank_query() -> LibraryQuery {
        LibraryQuery {
            text: String::new(),
            scope: LibraryScope::All,
            language_names: BTreeMap::new(),
            authors: Vec::new(),
            subjects: Vec::new(),
            languages: Vec::new(),
            formats: Vec::new(),
            projects: Vec::new(),
            year_from: None,
            year_to: None,
            modified: ModifiedPeriod::Any,
        }
    }

    #[test]
    fn the_query_is_read_from_the_interface_names() {
        let read = |json: &str| serde_json::from_str::<LibraryQuery>(json).unwrap();
        let sent = r#"{"text": "redes", "scope": "subject", "languageNames": {"pt": "português"}}"#;
        let expected = LibraryQuery {
            text: "redes".into(),
            scope: LibraryScope::Subject,
            language_names: BTreeMap::from([("pt".into(), "português".into())]),
            ..blank_query()
        };
        assert_eq!(read(sent), expected);
        assert_eq!(read("{}"), blank_query());
    }

    #[test]
    fn scope_language_names_three_letter_and_underscore_tags() {
        let entries = vec![
            with_extra("tres.epub", "language", "por"),
            with_extra("sublinhado.epub", "language", "PT_br"),
            with_extra("ingles.epub", "language", "eng"),
            named("portugues.pdf"),
        ];
        let query = LibraryQuery {
            language_names: BTreeMap::from([("pt".into(), "Português".into())]),
            ..in_scope(LibraryScope::Language, "portugues")
        };
        assert_eq!(found(entries, &query), ["tres.epub", "sublinhado.epub"]);
    }
}
