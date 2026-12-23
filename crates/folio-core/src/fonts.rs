//! The font families installed on the system, for the font preferences.

use std::collections::BTreeMap;

use crate::preferences::validate_font;

/// The families the preferences accept, sorted and without repeats. Hidden
/// ones (`.` first) are left out. Android has none: fontdb does not scan it.
pub fn installed_families() -> Vec<String> {
    let mut database = fontdb::Database::new();
    database.load_system_fonts();
    let names = database
        .faces()
        .filter_map(|face| face.families.first())
        .filter_map(|(name, _)| validate_font(name).ok())
        .filter(|name| !name.starts_with('.'));
    let sorted: BTreeMap<_, _> = names.map(|name| (name.to_lowercase(), name)).collect();
    sorted.into_values().collect()
}
