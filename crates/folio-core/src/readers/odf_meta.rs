//! The `meta.xml` properties shared by every OpenDocument format (ODS, ODT).

use jiff::Timestamp;
use jiff::civil::DateTime;
use serde_json::{Map, Value};

use super::{Element, Package, ReadError};
use crate::model::Metadata;

/// The properties in the `meta.xml` of an OpenDocument package (spec 12), of
/// no more than `max_nodes` nodes.
pub(crate) fn odf_metadata(package: &mut Package, max_nodes: usize) -> Result<Metadata, ReadError> {
    let document = package.optional_xml_within("meta.xml", max_nodes)?;
    let meta = document.as_ref().and_then(|d| d.child("meta"));
    Ok(meta.map(meta_metadata).unwrap_or_default())
}

fn meta_metadata(meta: &Element) -> Metadata {
    let property = |name: &str| property(meta, name);
    Metadata {
        title: property("title"),
        author: property("initial-creator").or_else(|| property("creator")),
        subject: property("subject"),
        keywords: keywords(meta),
        created_at: property("creation-date").and_then(|text| millis(&text)),
        modified_at: property("date").and_then(|text| millis(&text)),
        extra: extra(meta),
        ..Metadata::default()
    }
}

/// The trimmed text of the element `name`; `None` when missing or blank.
fn property(meta: &Element, name: &str) -> Option<String> {
    let text = meta.child(name)?.text();
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Each `meta:keyword`, trimmed, the blank ones left out.
fn keywords(meta: &Element) -> Vec<String> {
    let texts = meta
        .descendants("keyword")
        .into_iter()
        .map(|k| k.text().trim().to_string());
    texts.filter(|k| !k.is_empty()).collect()
}

/// An ODF date (`2026-03-18T21:30:00`, with or without a zone) in ms UTC; a
/// date without a zone is taken as UTC.
fn millis(text: &str) -> Option<i64> {
    if let Ok(instant) = text.parse::<Timestamp>() {
        return Some(instant.as_millisecond());
    }
    let local = text.parse::<DateTime>().ok()?;
    let instant = jiff::tz::TimeZone::UTC.to_timestamp(local).ok()?;
    Some(instant.as_millisecond())
}

/// The comments and the revision, by the names Properties shows.
fn extra(meta: &Element) -> Map<String, Value> {
    let fields = [("comments", "description"), ("revision", "editing-cycles")];
    fields
        .into_iter()
        .filter_map(|(key, name)| Some((key.to_string(), Value::String(property(meta, name)?))))
        .collect()
}
