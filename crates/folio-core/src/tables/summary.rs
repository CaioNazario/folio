//! The metadata of a table, from its first bytes (spec 12, "Metadados").

use std::io;
use std::path::Path;

use serde_json::{Map, Value, json};

use super::TableLimits;
use super::header::looks_like_header;
use super::probe::probe;
use crate::model::Metadata;

/// What the start of the table at `path` says: columns, separator, encoding
/// and whether the first row looks like a header.
pub fn table_metadata(path: &Path, tsv: bool, limits: TableLimits) -> io::Result<Metadata> {
    let probe = probe(path, tsv, limits)?;
    let extra = json!({
        "columns": probe.columns,
        "separator": probe.separator,
        "encoding": probe.encoding,
        "header": looks_like_header(&probe.first_row),
    });
    Ok(Metadata {
        extra: match extra {
            Value::Object(map) => map,
            _ => Map::new(),
        },
        ..Metadata::default()
    })
}
