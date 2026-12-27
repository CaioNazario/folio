//! The dates of the library filters (spec 17, "Ano" and `modified`).

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp};

use super::{LibraryDocument, LibraryQuery, ModifiedPeriod};

/// Whether the year of `document` is within the range of `query`.
pub(super) fn in_years(document: &LibraryDocument, query: &LibraryQuery, zone: &TimeZone) -> bool {
    if query.year_from.is_none() && query.year_to.is_none() {
        return true;
    }
    let from = query.year_from.unwrap_or(i32::MIN);
    let to = query.year_to.unwrap_or(i32::MAX);
    year(document, zone).is_some_and(|year| (from..=to).contains(&i32::from(year)))
}

/// The year of the document date, stored in UTC; without one, the year of
/// the modification in `zone`.
fn year(document: &LibraryDocument, zone: &TimeZone) -> Option<i16> {
    let declared = document.document_date;
    declared
        .and_then(|date| date_in(date, &TimeZone::UTC))
        .or_else(|| date_in(document.modified_at, zone))
        .map(Date::year)
}

/// Whether `document` was modified within `period`, seen at `now` (ms UTC) in
/// `zone`. A date in the future is within the last days.
pub(super) fn in_period(
    document: &LibraryDocument,
    period: ModifiedPeriod,
    now: i64,
    zone: &TimeZone,
) -> bool {
    if period == ModifiedPeriod::Any {
        return true;
    }
    let dates = date_in(document.modified_at, zone).zip(date_in(now, zone));
    dates.is_some_and(|(modified, today)| dated_within(period, modified, today))
}

fn dated_within(period: ModifiedPeriod, modified: Date, today: Date) -> bool {
    match period {
        ModifiedPeriod::Any => true,
        ModifiedPeriod::Last7Days => since(modified, today, 6),
        ModifiedPeriod::Last30Days => since(modified, today, 29),
        ModifiedPeriod::ThisYear => modified.year() == today.year(),
        ModifiedPeriod::EarlierYears => modified.year() < today.year(),
    }
}

/// Whether `date` is no earlier than `days_before` days before `today`.
fn since(date: Date, today: Date, days_before: i64) -> bool {
    let first = today.checked_sub(Span::new().days(days_before));
    first.is_ok_and(|first| date >= first)
}

fn date_in(millis: i64, zone: &TimeZone) -> Option<Date> {
    let instant = Timestamp::from_millisecond(millis).ok()?;
    Some(zone.to_datetime(instant).date())
}
