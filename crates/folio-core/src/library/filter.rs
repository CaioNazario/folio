//! The filters of the library (spec 17, "Pesquisa e filtros"), over the list
//! already built.

use std::borrow::Borrow;

use jiff::tz::TimeZone;

use super::counts::Tally;
#[cfg(test)]
use super::document::Entry;
use super::document::Listed;
use super::period::{in_period, in_years};
use super::search::search;
use super::{LibraryQuery, LibraryResult};

/// The documents of `entries` that `query` asks for, in the same order, as
/// seen at the instant `now` (ms UTC) in the time zone `zone`.
pub(super) fn filter<E: Listed>(
    entries: impl IntoIterator<Item = E>,
    query: &LibraryQuery,
    now: i64,
    zone: &TimeZone,
) -> LibraryResult {
    let mut documents = search(entries, query);
    documents.retain(|document| {
        let document = (*document).borrow();
        in_years(document, query, zone) && in_period(document, query.modified, now, zone)
    });
    let mut tally = Tally::new(query);
    documents.retain(|document| tally.take(document.borrow(), query));
    LibraryResult {
        documents: documents.into_iter().map(Into::into).collect(),
        counts: tally.counts(),
    }
}

#[cfg(test)]
mod tests;
