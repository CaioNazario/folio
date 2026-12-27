//! The scalars of a front matter, which is loaded with each one as the text in
//! the file and resolved here where its type matters.

use std::borrow::Cow;
use std::collections::HashSet;

use saphyr::{Scalar, ScalarStyle, Tag, Yaml};

/// `value` with its scalars resolved, as saphyr would load it.
pub fn resolved<'a>(value: &'a Yaml<'_>) -> Yaml<'a> {
    match value {
        Yaml::Representation(text, style, tag) => {
            Yaml::value_from_cow_and_metadata(Cow::Borrowed(text), *style, tag.as_ref())
        }
        Yaml::Sequence(items) => Yaml::Sequence(items.iter().map(resolved).collect()),
        Yaml::Mapping(map) => Yaml::Mapping(
            map.iter()
                .map(|(key, value)| (resolved(key), resolved(value)))
                .collect(),
        ),
        Yaml::Tagged(tag, inner) => Yaml::Tagged(tag.clone(), Box::new(resolved(inner))),
        _ => value.clone(),
    }
}

/// Whether a map anywhere in `value` has a scalar key twice once resolved, as
/// `a` and `"a"`: the loader only compares them as written. Lists and maps as
/// keys are left to it: resolving them at each level of keys inside keys takes
/// time with the square of the depth, and they are no field.
pub fn repeats_a_key(value: &Yaml<'_>) -> bool {
    match value {
        Yaml::Sequence(items) => items.iter().any(repeats_a_key),
        Yaml::Tagged(_, inner) => repeats_a_key(inner),
        Yaml::Mapping(map) => {
            let mut seen = HashSet::new();
            map.iter().any(|(key, value)| {
                repeats_a_key(key) || repeats_a_key(value) || is_repeated(&mut seen, key)
            })
        }
        _ => false,
    }
}

/// A tag that does not fit its scalar leaves no key to compare.
fn is_repeated<'a>(seen: &mut HashSet<Yaml<'a>>, key: &'a Yaml<'_>) -> bool {
    if !matches!(key, Yaml::Representation(..)) {
        return false;
    }
    let key = resolved(key);
    !key.is_badvalue() && !seen.insert(key)
}

/// A title, author, date or tag: the text of a scalar as written, so `007`
/// stays `007`. As in a key, a tag is dropped and a list or a map is no text.
/// A null is absent.
pub fn field_text(value: &Yaml<'_>) -> Option<String> {
    match value {
        Yaml::Representation(text, style, tag) => {
            (!is_null(text, *style, tag.as_ref())).then(|| text.to_string())
        }
        Yaml::Tagged(_, inner) => field_text(inner),
        _ => None,
    }
}

/// saphyr resolves `!!null` only from `~` and `null`: tagged so, the empty text
/// and the other spellings are null too.
fn is_null(text: &str, style: ScalarStyle, tag: Option<&Cow<'_, Tag>>) -> bool {
    if style != ScalarStyle::Plain {
        return false;
    }
    let core = tag.filter(|tag| tag.is_yaml_core_schema());
    if core.is_some_and(|tag| tag.suffix == "null") {
        return matches!(text, "" | "~" | "null" | "Null" | "NULL");
    }
    let scalar = Scalar::parse_from_cow_and_metadata(Cow::Borrowed(text), style, core);
    matches!(scalar, Some(Scalar::Null))
}
