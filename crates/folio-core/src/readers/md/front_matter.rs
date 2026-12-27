//! YAML front matter as document metadata (spec 07, "Metadados").

use saphyr::{Yaml, YamlLoader};
use saphyr_parser::Parser;

use super::date::apply_date;
use super::yaml_json::{key_text, to_json};
use super::yaml_limits::exceeds_limits;
use super::yaml_scalar::{field_text, repeats_a_key};
use crate::model::Metadata;

/// The metadata in a front matter block, delimiters included.
pub fn metadata_of(front_matter: &str) -> Metadata {
    let mut metadata = Metadata::default();
    let body = yaml_body(front_matter);
    let Some(document) = first_document(&body) else {
        return metadata;
    };
    let fields = untagged(&document).as_mapping();
    for (key, value) in fields.into_iter().flatten() {
        let Some(key) = key_text(key) else {
            continue;
        };
        apply(&mut metadata, &key, value);
    }
    metadata
}

/// A tag such as `!post` on the whole map says nothing about its fields.
fn untagged<'a, 'input>(value: &'a Yaml<'input>) -> &'a Yaml<'input> {
    match value {
        Yaml::Tagged(_, inner) => inner,
        _ => value,
    }
}

/// The first YAML document of `yaml`, with each scalar as the text in the file:
/// none when it is invalid or past the limits.
fn first_document(yaml: &str) -> Option<Yaml<'_>> {
    if exceeds_limits(yaml) {
        return None;
    }
    let mut loader = YamlLoader::<Yaml>::default();
    loader.early_parse(false);
    Parser::new_from_str(yaml).load(&mut loader, true).ok()?;
    // What the loader rejects, such as a repeated key, is not a parser error.
    if loader.error().is_some() {
        return None;
    }
    let document = loader.into_documents().into_iter().next()?;
    (!repeats_a_key(&document)).then_some(document)
}

/// The lines between the opening and the closing `---`.
fn yaml_body(front_matter: &str) -> String {
    let lines = front_matter.lines().skip(1);
    let body: Vec<&str> = lines.take_while(|line| line.trim_end() != "---").collect();
    body.join("\n")
}

/// Records the field `key` of the front matter in `metadata`.
fn apply(metadata: &mut Metadata, key: &str, value: &Yaml<'_>) {
    let text = field_text(value);
    match key {
        "title" => metadata.title = text,
        "author" => metadata.author = text,
        "tags" | "keywords" => apply_keywords(metadata, texts(value)),
        "date" => apply_date(metadata, text),
        _ => {
            metadata.extra.insert(key.to_string(), to_json(value));
        }
    }
}

/// An empty field does not erase what the other one of the two gave.
fn apply_keywords(metadata: &mut Metadata, keywords: Vec<String>) {
    if !keywords.is_empty() {
        metadata.keywords = keywords;
    }
}

/// The texts of a YAML sequence, or the single one given instead. A blank one
/// is no tag.
fn texts(value: &Yaml<'_>) -> Vec<String> {
    if let Yaml::Tagged(_, inner) = value {
        return texts(inner);
    }
    let Some(items) = value.as_sequence() else {
        return field_text(value)
            .filter(|text| is_filled(text))
            .into_iter()
            .collect();
    };
    items
        .iter()
        .filter_map(field_text)
        .filter(|text| is_filled(text))
        .collect()
}

fn is_filled(text: &str) -> bool {
    !text.trim().is_empty()
}

#[cfg(test)]
mod tests {
    use crate::model::{Block, Inline, Metadata};
    use crate::readers::read_md;

    /// 2026-11-15T00:00:00Z, in ms.
    const NOV_15: i64 = 1_794_700_800_000;

    fn metadata(front_matter: &str) -> Metadata {
        read_md(format!("---\n{front_matter}---\n\nCorpo\n").as_bytes()).metadata
    }

    #[test]
    fn md_metadata_reads_title_author_tags_and_date() {
        let read =
            metadata("title: Relatório\nauthor: Ana\ntags: [estudo, rust]\ndate: 2026-11-15\n");

        assert_eq!(
            read,
            Metadata {
                title: Some("Relatório".to_string()),
                author: Some("Ana".to_string()),
                keywords: vec!["estudo".to_string(), "rust".to_string()],
                created_at: Some(NOV_15),
                ..Metadata::default()
            }
        );
    }

    #[test]
    fn md_metadata_accepts_keywords_instead_of_tags() {
        let read = metadata("keywords:\n  - contrato\n  - aluguel\n");

        assert_eq!(read.keywords, ["contrato", "aluguel"]);
    }

    #[test]
    fn md_metadata_accepts_single_string_tag() {
        assert_eq!(metadata("tags: estudo\n").keywords, ["estudo"]);
    }

    #[test]
    fn md_metadata_parses_rfc3339_date() {
        let read = metadata("date: 2026-11-15T14:30:00-03:00\n");

        // 17:30 UTC.
        assert_eq!(read.created_at, Some(NOV_15 + 17 * 3_600_000 + 30 * 60_000));
    }

    #[test]
    fn md_metadata_keeps_unparseable_date_in_extra() {
        let read = metadata("date: semana que vem\n");

        assert_eq!(
            (read.created_at, read.extra.get("date")),
            (None, Some(&serde_json::json!("semana que vem")))
        );
    }

    #[test]
    fn md_metadata_puts_other_fields_in_extra() {
        let read = metadata(
            "title: T\nlang: pt\ndraft: true\nversion: 3\nratio: 1.5\nempty:\nnested:\n  list: [1, x]\n",
        );

        let expected = serde_json::json!({
            "lang": "pt",
            "draft": true,
            "version": 3,
            "ratio": 1.5,
            "empty": null,
            "nested": { "list": [1, "x"] },
        });
        assert_eq!(serde_json::Value::Object(read.extra), expected);
    }

    #[test]
    fn a_numeric_title_is_kept_as_text() {
        let read = metadata("title: 007\nauthor: 1.10\ndate: 2026\n");

        let date = ("date".to_string(), serde_json::json!("2026"));
        assert_eq!(
            read,
            Metadata {
                title: Some("007".to_string()),
                author: Some("1.10".to_string()),
                extra: serde_json::Map::from_iter([date]),
                ..Metadata::default()
            }
        );
    }

    #[test]
    fn an_empty_field_is_absent() {
        assert_eq!(metadata("title:\nauthor:\ntags:\n"), Metadata::default());
    }

    #[test]
    fn numeric_and_boolean_tags_are_kept_as_text() {
        let read =
            metadata("tags: [1984, 007, 1.10, 1_000, true, !x 5, null, ~, [a], {b: 1}, fim]\n");

        let tags = ["1984", "007", "1.10", "1_000", "true", "5", "fim"];
        assert_eq!(read.keywords, tags);
    }

    #[test]
    fn a_key_with_a_tag_that_does_not_fit_keeps_the_other_fields() {
        let read = metadata("!!int foo: title\nauthor: Ana\n");

        let author = Some("Ana".to_string());
        assert_eq!(
            read,
            Metadata {
                author,
                ..Metadata::default()
            }
        );
    }

    #[test]
    fn an_explicit_null_is_absent() {
        let read = metadata("title: !!null\nauthor: !!null Null\ntags: [!!null NULL, fim]\n");

        let keywords = vec!["fim".to_string()];
        assert_eq!(
            read,
            Metadata {
                keywords,
                ..Metadata::default()
            }
        );
    }

    #[test]
    fn a_tagged_list_of_tags_is_kept() {
        let read = metadata("tags: !set [a, b]\n");

        assert_eq!(read.keywords, ["a", "b"]);
    }

    #[test]
    fn a_front_matter_the_loader_rejects_gives_no_metadata() {
        let two_documents = metadata("title: T\n...\na: 1\nb: 2\n");
        assert_eq!(two_documents.title.as_deref(), Some("T"));

        let read = metadata("title: T\n...\na: 1\na: 2\n");
        assert_eq!(read, Metadata::default());
    }

    #[test]
    fn a_key_repeated_once_resolved_is_rejected() {
        let unrepeated = metadata("title: T\na: 1\nb: {a: 2}\n");
        assert_eq!(unrepeated.title.as_deref(), Some("T"));

        let repeated = [
            "title: T\na: 1\na: 2\n",
            "title: T\na: 1\n\"a\": 2\n",
            "title: T\nm: {a: 1, \"a\": 2}\n",
        ];
        assert_eq!(
            repeated.map(metadata),
            [(); 3].map(|()| Metadata::default())
        );
    }

    #[test]
    fn front_matter_with_invalid_yaml_yields_no_metadata() {
        let model = read_md(b"---\ntitle: [aberto\n---\n\nCorpo\n");

        assert_eq!(model.metadata, Metadata::default());
        assert_eq!(model.blocks.len(), 1);
    }

    #[test]
    fn toml_front_matter_is_kept_as_body_text() {
        let model = read_md(b"+++\ntitle = 'T'\n+++\n\nCorpo\n");

        let text = |s: &str| Inline::Text(s.to_string());
        assert_eq!(model.metadata, Metadata::default());
        assert_eq!(
            model.blocks[0],
            Block::Paragraph(vec![
                text("+++"),
                text(" "),
                text("title = 'T'"),
                text(" "),
                text("+++"),
            ])
        );
    }

    #[test]
    fn front_matter_nested_past_the_limit_is_ignored() {
        // The top mapping is one level, each `- ` another.
        let nested = |dashes: usize| format!("title: T\nx:\n{}a\n", "- ".repeat(dashes));
        // Each alias adds the 40 levels of the anchor it repeats.
        let (open, close) = ("[".repeat(40), "]".repeat(40));
        let aliased = format!("title: T\na: &a {open}{close}\nb: {open}*a{close}\n");
        let title = |yaml: &str| metadata(yaml).title;
        let kept = Some("T".to_string());

        assert_eq!(
            [title(&nested(63)), title(&nested(64)), title(&aliased)],
            [kept, None, None]
        );
    }

    #[test]
    fn a_key_nested_in_keys_does_not_grow_at_each_level() {
        let read = metadata("x:\n  ? ? ? ? a\n");

        assert_eq!(
            serde_json::Value::Object(read.extra),
            serde_json::json!({ "x": {} })
        );
    }

    #[test]
    fn a_common_front_matter_keeps_all_its_fields() {
        let read = metadata(concat!(
            "title: T\ntags: [a, b]\n",
            "revisions:\n  1: draft\n  true: [x, 2]\n  2026-11-15: {by: Ana}\n",
            "authors:\n  - {name: Ana, age: 30}\n",
        ));
        let extra = serde_json::json!({
            "revisions": { "1": "draft", "true": ["x", 2], "2026-11-15": { "by": "Ana" } },
            "authors": [{ "name": "Ana", "age": 30 }],
        });

        assert_eq!(read.title.as_deref(), Some("T"));
        assert_eq!(read.keywords, ["a", "b"]);
        assert_eq!(serde_json::Value::Object(read.extra), extra);
    }

    #[test]
    fn top_level_keys_follow_the_same_rule_as_nested_ones() {
        let read = metadata("1: draft\n2: final\n? [a, b]\n: list\n");

        assert_eq!(
            serde_json::Value::Object(read.extra),
            serde_json::json!({ "1": "draft", "2": "final" })
        );
    }

    #[test]
    fn empty_keywords_do_not_erase_the_tags() {
        let both = metadata("tags: [a, b]\nkeywords: [c]\n");
        assert_eq!(both.keywords, ["c"]);

        let empty = [
            "tags: [a, b]\nkeywords:\n",
            "tags: [a, b]\nkeywords: null\n",
            "tags: [a, b]\nkeywords: []\n",
            "tags: [a, b]\nkeywords: \"\"\n",
            "tags: [a, b]\nkeywords: [\"\"]\n",
        ];
        assert_eq!(
            empty.map(|yaml| metadata(yaml).keywords),
            [(); 5].map(|()| vec!["a".to_string(), "b".to_string()])
        );
    }

    #[test]
    fn numeric_keys_are_told_apart_by_their_text() {
        let read = metadata("title: T\nrevisions: {1.1: a, 1.10: b}\n");

        let revisions = serde_json::json!({ "1.1": "a", "1.10": "b" });
        assert_eq!(
            (read.title.as_deref(), read.extra.get("revisions")),
            (Some("T"), Some(&revisions))
        );
    }

    #[test]
    fn keys_with_the_same_text_are_a_repeat() {
        let distinct = metadata("title: T\nextra: {1: a, \"2\": b}\n");
        assert_eq!(distinct.title.as_deref(), Some("T"));

        let repeated = [
            "title: T\na: 1\n\"a\": 2\n",
            "title: T\n1: a\n\"1\": b\n",
            "title: T\n!x title: U\n",
            "title: T\nnested: {1: a, \"1\": b}\n",
        ];
        assert_eq!(
            repeated.map(metadata),
            [(); 4].map(|()| Metadata::default())
        );
    }

    #[test]
    fn a_tag_on_the_whole_front_matter_is_ignored() {
        let read = metadata("!post\ntitle: T\nauthor: Ana\n");

        assert_eq!(
            (read.title.as_deref(), read.author.as_deref()),
            (Some("T"), Some("Ana"))
        );
    }

    #[test]
    fn an_empty_field_with_a_core_tag_is_absent() {
        let quoted = metadata("title: !!str \"7\"\nauthor: !!int 7\n");
        assert_eq!(
            (quoted.title.as_deref(), quoted.author.as_deref()),
            (Some("7"), Some("7"))
        );
        // `!!str` says the empty text is a text, as `""` does.
        let text = metadata("title: !!str\n");
        assert_eq!(text.title.as_deref(), Some(""));

        let read = metadata("title: !!int\nauthor: !!bool\ndate: !!float\ntags: [!!int , a]\n");

        assert_eq!(
            read,
            Metadata {
                keywords: vec!["a".to_string()],
                ..Metadata::default()
            }
        );
    }

    #[test]
    fn a_field_without_a_name_is_ignored() {
        let quoted = metadata("\"\": rascunho\n");
        let named = ("".to_string(), serde_json::json!("rascunho"));
        assert_eq!(quoted.extra, [named].into_iter().collect());

        let read = metadata("title: T\n: rascunho\nauthor: Ana\nnested: {a: 1}\n");

        let extra = serde_json::json!({ "nested": { "a": 1 } });
        assert_eq!(
            (
                read.title.as_deref(),
                read.author.as_deref(),
                serde_json::Value::Object(read.extra)
            ),
            (Some("T"), Some("Ana"), extra)
        );
    }
}
