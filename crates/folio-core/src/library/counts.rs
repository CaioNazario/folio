//! The counts of each filter of the library (spec 17, "Pesquisa e filtros").

use std::collections::BTreeMap;

use super::language::primary_language;
use super::{LibraryDocument, LibraryQuery};
use crate::documents::Format;

/// A value of a filter and how many documents have it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ValueCount<T> {
    pub value: T,
    pub count: usize,
}

/// The values of each filter, in their own order. Each is counted with the
/// text and the other filters, not with itself; the empty value counts the
/// documents without that data.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FilterCounts {
    pub authors: Vec<ValueCount<String>>,
    pub subjects: Vec<ValueCount<String>>,
    pub languages: Vec<ValueCount<String>>,
    pub formats: Vec<ValueCount<Format>>,
    pub projects: Vec<ValueCount<String>>,
}

/// The counts as the documents go by.
pub(super) struct Tally {
    authors: BTreeMap<String, usize>,
    subjects: BTreeMap<String, usize>,
    languages: BTreeMap<String, usize>,
    formats: BTreeMap<Format, usize>,
    projects: BTreeMap<String, usize>,
}

impl Tally {
    /// The chosen values start at zero, so that they stay in the counts.
    pub(super) fn new(query: &LibraryQuery) -> Self {
        Self {
            authors: unseen(&query.authors),
            subjects: unseen(&query.subjects),
            languages: unseen(&query.languages),
            formats: unseen(&query.formats),
            projects: unseen(&query.projects),
        }
    }

    /// Counts `document`, which already has the text and the dates of
    /// `query`, and tells whether it also passes every filter of values.
    pub(super) fn take(&mut self, document: &LibraryDocument, query: &LibraryQuery) -> bool {
        let values = Values::of(document);
        let passes = values.passes(query);
        let failed = passes.iter().filter(|passed| !**passed).count();
        // A filter counts the documents that only it, if any, leaves out.
        self.add(&values, passes.map(|passed| failed == usize::from(!passed)));
        failed == 0
    }

    /// Adds `values` to the filters marked in `counted`, in the order of
    /// [`Values::passes`].
    fn add(&mut self, values: &Values<'_>, counted: [bool; 5]) {
        let [author, subject, language, format, project] = counted;
        if author {
            add(&mut self.authors, values.author);
        }
        if subject {
            add_each(&mut self.subjects, values.subjects);
        }
        if language {
            add(&mut self.languages, &values.language);
        }
        if format {
            *self.formats.entry(values.format).or_default() += 1;
        }
        if project {
            add(&mut self.projects, values.project);
        }
    }

    pub(super) fn counts(self) -> FilterCounts {
        FilterCounts {
            authors: listed(self.authors),
            subjects: listed(self.subjects),
            languages: listed(self.languages),
            formats: listed(self.formats),
            projects: listed(self.projects),
        }
    }
}

/// What the filters of values look at in a document. Missing data is the
/// empty value.
struct Values<'a> {
    author: &'a str,
    subjects: &'a [String],
    language: String,
    format: Format,
    project: &'a str,
}

impl<'a> Values<'a> {
    fn of(document: &'a LibraryDocument) -> Self {
        let language = document.language.as_deref().map(primary_language);
        // `und` declares that the language is unknown.
        let language = language.filter(|code| code != "und");
        Self {
            author: document.author.as_deref().unwrap_or_default(),
            subjects: &document.subjects,
            language: language.unwrap_or_default(),
            format: document.format,
            project: document.project.as_deref().unwrap_or_default(),
        }
    }

    /// Whether each filter of `query` lets the document through.
    fn passes(&self, query: &LibraryQuery) -> [bool; 5] {
        [
            chosen(&query.authors, self.author),
            any_chosen(&query.subjects, self.subjects),
            chosen(&query.languages, &self.language),
            query.formats.is_empty() || query.formats.contains(&self.format),
            chosen(&query.projects, self.project),
        ]
    }
}

/// Whether `value` is one of the `values` of a filter, or none was chosen.
fn chosen(values: &[String], value: &str) -> bool {
    values.is_empty() || values.iter().any(|v| v == value)
}

/// [`chosen`] for data with several values: any of them will do.
fn any_chosen(values: &[String], data: &[String]) -> bool {
    if data.is_empty() {
        return chosen(values, "");
    }
    data.iter().any(|value| chosen(values, value))
}

fn add(counts: &mut BTreeMap<String, usize>, value: &str) {
    match counts.get_mut(value) {
        Some(count) => *count += 1,
        None => {
            counts.insert(value.to_string(), 1);
        }
    }
}

/// [`add`] for data with several values; none counts as the empty value.
fn add_each(counts: &mut BTreeMap<String, usize>, data: &[String]) {
    if data.is_empty() {
        add(counts, "");
    }
    for value in data {
        add(counts, value);
    }
}

fn unseen<T: Clone + Ord>(chosen: &[T]) -> BTreeMap<T, usize> {
    chosen.iter().map(|value| (value.clone(), 0)).collect()
}

fn listed<T>(counts: BTreeMap<T, usize>) -> Vec<ValueCount<T>> {
    let counts = counts.into_iter();
    counts
        .map(|(value, count)| ValueCount { value, count })
        .collect()
}
