//! The EXIF facts of a JPEG (spec 13): orientation, the date taken and the
//! camera. The GPS tags are never asked for.

use std::fs::File;
use std::io::{BufRead, BufReader, Seek};
use std::path::Path;

use exif::{Exif, In, Reader, Tag, Value};

/// What the Folio keeps from the EXIF of a photo.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ExifFacts {
    pub orientation: Option<u16>,
    /// `DateTimeOriginal` as the UTC instant with the same numbers, in ms.
    pub taken_at: Option<i64>,
    pub camera: Option<String>,
}

/// The EXIF facts of the JPEG at `path`; none when it has no readable EXIF.
pub(crate) fn read_exif(path: &Path) -> ExifFacts {
    let Ok(file) = File::open(path) else {
        return ExifFacts::default();
    };
    exif_of(&mut BufReader::new(file))
}

/// [`read_exif`] of a JPEG already in memory or open.
pub(crate) fn exif_of(jpeg: &mut (impl BufRead + Seek)) -> ExifFacts {
    let Ok(exif) = Reader::new().read_from_container(jpeg) else {
        return ExifFacts::default();
    };
    ExifFacts {
        orientation: exif
            .get_field(Tag::Orientation, In::PRIMARY)
            .and_then(|f| f.value.get_uint(0))
            .and_then(|v| u16::try_from(v).ok()),
        taken_at: text(&exif, Tag::DateTimeOriginal).and_then(|t| parse_date(&t)),
        camera: camera(
            text(&exif, Tag::Make).as_deref(),
            text(&exif, Tag::Model).as_deref(),
        ),
    }
}

/// The title, author and date of an EXIF segment, for the formats that
/// store them as text.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ExifTexts {
    pub title: Option<String>,
    pub author: Option<String>,
    /// `DateTimeOriginal` as ISO 8601 without a zone (EXIF has none).
    pub created: Option<String>,
}

/// The texts of the EXIF `tiff` (the `APP1` payload after `Exif\0\0`);
/// none when it cannot be read.
pub(crate) fn read_texts(tiff: &[u8]) -> ExifTexts {
    let Ok(exif) = Reader::new().read_raw(tiff.to_vec()) else {
        return ExifTexts::default();
    };
    ExifTexts {
        title: text(&exif, Tag::ImageDescription),
        author: text(&exif, Tag::Artist),
        created: text(&exif, Tag::DateTimeOriginal).and_then(|t| iso_date(&t)),
    }
}

/// `2024-05-01T10:20:30` as the EXIF `2024:05:01 10:20:30`; `None` when it is
/// not exactly that shape or not a real date and time.
pub(crate) fn exif_date(iso: &str) -> Option<String> {
    let exif = iso.replacen('T', " ", 1).replacen('-', ":", 2);
    iso_date(&exif).map(|_| exif)
}

/// `2024:05:01 10:20:30` as `2024-05-01T10:20:30`; `None` when malformed.
fn iso_date(text: &str) -> Option<String> {
    let shape = "dddd:dd:dd dd:dd:dd";
    let exact = text.len() == shape.len()
        && text
            .bytes()
            .zip(shape.bytes())
            .all(|(got, want)| match want {
                b'd' => got.is_ascii_digit(),
                separator => got == separator,
            });
    parse_date(text).filter(|_| exact)?;
    let (date, time) = text.split_once(' ')?;
    Some(format!("{}T{time}", date.replace(':', "-")))
}

/// The text of the ASCII field `tag`, trimmed; `None` when empty or absent.
fn text(exif: &Exif, tag: Tag) -> Option<String> {
    let field = exif.get_field(tag, In::PRIMARY)?;
    let Value::Ascii(values) = &field.value else {
        return None;
    };
    let text = String::from_utf8_lossy(values.first()?);
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\0');
    (!text.is_empty()).then(|| text.to_string())
}

/// The dimensions after the EXIF `orientation` is applied: values 5 to 8
/// turn the image a quarter, so width and height swap.
pub(crate) fn oriented(width: u32, height: u32, orientation: Option<u16>) -> (u32, u32) {
    match orientation {
        Some(5..=8) => (height, width),
        _ => (width, height),
    }
}

/// `DateTimeOriginal` text ("2024:03:15 14:30:00") as the UTC instant with
/// the same numbers, in milliseconds.
fn parse_date(text: &str) -> Option<i64> {
    let numbers = text
        .split([':', ' '])
        .map(|part| part.parse::<i64>().ok())
        .collect::<Option<Vec<_>>>()?;
    let [year, month, day, hour, minute, second] = numbers[..] else {
        return None;
    };
    let valid = (1..=12).contains(&month) && (1..=31).contains(&day);
    let valid = valid && hour < 24 && minute < 60 && second < 60;
    let seconds = days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
    valid.then_some(seconds * 1000)
}

/// Days from 1970-01-01 to the civil date (proleptic Gregorian).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The camera from `Make` and `Model`.
fn camera(make: Option<&str>, model: Option<&str>) -> Option<String> {
    match (make, model) {
        (Some(make), Some(model)) if model.starts_with(first_word(make)) => Some(model.into()),
        (Some(make), Some(model)) => Some(format!("{make} {model}")),
        (one, other) => one.or(other).map(String::from),
    }
}

/// The first word of a maker name ("NIKON" of "NIKON CORPORATION").
fn first_word(make: &str) -> &str {
    make.split_whitespace().next().unwrap_or(make)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::images::test_images::{Exif, jpeg, write};

    fn facts(exif: Option<Exif>) -> ExifFacts {
        let dir = tempfile::tempdir().unwrap();
        read_exif(&write(dir.path(), "a.jpg", &jpeg(4, 3, exif.as_ref())))
    }

    #[test]
    fn exif_absent_gives_no_orientation_date_or_camera() {
        assert_eq!(facts(None), ExifFacts::default());
    }

    #[test]
    fn corrupt_exif_segment_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let bytes = [&[0xff, 0xd8, 0xff, 0xe1, 0, 40][..], b"Exif\0\0II*\0"].concat();

        assert_eq!(
            read_exif(&write(dir.path(), "a.jpg", &bytes)),
            ExifFacts::default()
        );
    }

    #[test]
    fn orientation_1_keeps_dimensions() {
        assert_eq!(oriented(4, 3, Some(1)), (4, 3));
    }

    #[test]
    fn orientation_6_swaps_width_and_height() {
        assert_eq!(oriented(4, 3, Some(6)), (3, 4));
    }

    #[test]
    fn orientation_8_swaps_width_and_height() {
        assert_eq!(oriented(4, 3, Some(8)), (3, 4));
    }

    #[test]
    fn orientation_3_keeps_dimensions() {
        assert_eq!(oriented(4, 3, Some(3)), (4, 3));
    }

    #[test]
    fn orientation_5_and_7_swap_width_and_height() {
        assert_eq!([5, 7].map(|o| oriented(4, 3, Some(o))), [(3, 4); 2]);
    }

    #[test]
    fn orientation_2_and_4_keep_dimensions() {
        assert_eq!([2, 4].map(|o| oriented(4, 3, Some(o))), [(4, 3); 2]);
    }

    #[test]
    fn invalid_orientation_value_is_ignored() {
        assert_eq!([0, 9].map(|o| oriented(4, 3, Some(o))), [(4, 3); 2]);
    }

    #[test]
    fn orientation_is_read_from_the_exif() {
        let exif = Exif {
            orientation: Some(6),
            ..Exif::default()
        };

        assert_eq!(facts(Some(exif)).orientation, Some(6));
    }

    #[test]
    fn date_time_original_is_kept_as_written_without_timezone() {
        let expected = 1_710_513_000_000; // 2024-03-15T14:30:00Z

        assert_eq!(parse_date("2024:03:15 14:30:00"), Some(expected));
    }

    #[test]
    fn malformed_date_time_original_gives_no_date() {
        assert_eq!(parse_date("ontem de manhã"), None);
    }

    #[test]
    fn date_is_read_from_the_exif() {
        let exif = Exif {
            date: Some("2024:03:15 14:30:00"),
            ..Exif::default()
        };

        assert_eq!(facts(Some(exif)).taken_at, Some(1_710_513_000_000));
    }

    #[test]
    fn camera_joins_make_and_model() {
        assert_eq!(
            camera(Some("Canon"), Some("EOS 5D")),
            Some("Canon EOS 5D".into())
        );
    }

    #[test]
    fn camera_drops_make_repeated_at_start_of_model() {
        let result = camera(Some("NIKON CORPORATION"), Some("NIKON D80"));

        assert_eq!(result, Some("NIKON D80".into()));
    }

    #[test]
    fn camera_with_only_model_is_the_model() {
        assert_eq!(camera(None, Some("EOS 5D")), Some("EOS 5D".into()));
    }

    #[test]
    fn camera_with_only_make_is_the_make() {
        assert_eq!(camera(Some("Canon"), None), Some("Canon".into()));
    }

    #[test]
    fn camera_is_read_from_the_exif() {
        let exif = Exif {
            make: Some("Canon"),
            model: Some("EOS 5D"),
            ..Exif::default()
        };

        assert_eq!(facts(Some(exif)).camera, Some("Canon EOS 5D".into()));
    }
}
