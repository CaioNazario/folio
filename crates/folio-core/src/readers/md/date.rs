//! The `date` of a front matter.

use std::borrow::Cow;

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use serde_json::Value as JsonValue;

use crate::model::Metadata;

/// A date Folio cannot read is kept as written, in `extra`.
pub fn apply_date(metadata: &mut Metadata, text: Option<String>) {
    let Some(text) = text else { return };
    match date_millis(&text) {
        Some(millis) => metadata.created_at = Some(millis),
        None => {
            _ = metadata
                .extra
                .insert("date".to_string(), JsonValue::String(text))
        }
    }
}

/// An RFC 3339 instant, or a date with or without a time, taken as UTC, in ms.
/// The instant goes first: `DateTime` would drop its offset.
/// A date with a zone Folio cannot read is none.
fn date_millis(text: &str) -> Option<i64> {
    if let Ok(instant) = without_space_before_offset(text).parse::<Timestamp>() {
        return Some(instant.as_millisecond());
    }
    // A zone by name is one `DateTime` would skip, giving the wrong instant.
    if text.contains('[') {
        return None;
    }
    let local: DateTime = text.parse().ok()?;
    let instant = TimeZone::UTC.to_timestamp(local).ok()?;
    Some(instant.as_millisecond())
}

/// `14:30:00 -0300`, as Jekyll writes it, as `14:30:00-0300`.
fn without_space_before_offset(text: &str) -> Cow<'_, str> {
    match text.rsplit_once(' ') {
        Some((time, offset)) if offset.starts_with(['+', '-']) => {
            Cow::Owned(format!("{time}{offset}"))
        }
        _ => Cow::Borrowed(text),
    }
}

#[cfg(test)]
mod tests {
    use crate::model::Metadata;
    use crate::readers::read_md;

    /// 2026-11-15T00:00:00Z, in ms.
    const NOV_15: i64 = 1_794_700_800_000;

    fn metadata(front_matter: &str) -> Metadata {
        read_md(format!("---\n{front_matter}---\n\nCorpo\n").as_bytes()).metadata
    }

    #[test]
    fn a_compact_date_is_still_a_date() {
        assert_eq!(metadata("date: 20261115\n").created_at, Some(NOV_15));
    }

    #[test]
    fn a_date_with_a_time_and_no_offset_is_taken_as_utc() {
        // 22:30 UTC.
        let evening = NOV_15 + 22 * 3_600_000 + 30 * 60_000;
        let dates = [
            "date: 2026-11-15T22:30:00\n",
            "date: 2026-11-15 22:30:00\n",
            "date: 2026-11-15T22:30\n",
            "date: 2026-11-15T22:30:00Z\n",
        ];
        assert_eq!(
            dates.map(|yaml| metadata(yaml).created_at),
            [Some(evening); 4]
        );

        let read = metadata("date: amanhã\n");

        assert_eq!(
            (read.created_at, read.extra.get("date")),
            (None, Some(&serde_json::json!("amanhã")))
        );
    }

    #[test]
    fn a_space_before_the_offset_is_accepted() {
        // 17:30 UTC.
        let afternoon = NOV_15 + 17 * 3_600_000 + 30 * 60_000;
        let read = metadata("date: 2026-11-15 14:30:00 -0300\n");
        assert_eq!(read.created_at, Some(afternoon));

        let unreadable = [
            "2026-11-15 14:30:00 BRT",
            "2026-11-15T14:30:00[America/Sao_Paulo]",
        ];
        let kept = unreadable.map(|date| {
            let read = metadata(&format!("date: \"{date}\"\n"));
            (read.created_at, read.extra.get("date").cloned())
        });

        assert_eq!(
            kept,
            unreadable.map(|date| (None, Some(serde_json::json!(date))))
        );
    }
}
