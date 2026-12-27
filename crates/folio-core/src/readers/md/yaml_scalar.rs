//! The scalars of a front matter, which is loaded with each one as the text in
//! the file and resolved here where its type matters.

use std::borrow::Cow;
use std::collections::HashSet;

use saphyr::{Scalar, ScalarStyle, Tag, Yaml};

use super::yaml_json::key_text;

/// A scalar resolved as saphyr would load it; anything else comes back as it is.
pub fn resolved<'a>(value: &'a Yaml<'_>) -> Yaml<'a> {
    let Yaml::Representation(text, style, tag) = value else {
        return value.clone();
    };
    Yaml::value_from_cow_and_metadata(Cow::Borrowed(text), *style, tag.as_ref())
}

/// Whether a map anywhere in `value` has two scalar keys with the same name, as
/// `a` and `"a"`: the loader compares their quotes and tags too. Lists and maps as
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

/// A list, a map or a tag that does not fit its scalar leaves no key to compare.
fn is_repeated(seen: &mut HashSet<String>, key: &Yaml<'_>) -> bool {
    key_text(key).is_some_and(|text| !seen.insert(text))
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
/// and the other spellings are null too. Nothing written is null under the other
/// tags as well, but `!!str`, which makes it the empty text.
fn is_null(text: &str, style: ScalarStyle, tag: Option<&Cow<'_, Tag>>) -> bool {
    if style != ScalarStyle::Plain {
        return false;
    }
    let core = tag.filter(|tag| tag.is_yaml_core_schema());
    if core.is_some_and(|tag| tag.suffix == "null") {
        return matches!(text, "" | "~" | "null" | "Null" | "NULL");
    }
    if text.is_empty() {
        return core.is_none_or(|tag| tag.suffix != "str");
    }
    let scalar = Scalar::parse_from_cow_and_metadata(Cow::Borrowed(text), style, core);
    matches!(scalar, Some(Scalar::Null))
}
