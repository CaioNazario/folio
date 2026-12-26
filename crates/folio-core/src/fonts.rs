//! Font families installed on the system (spec 02, `preferences`).

use fontdb::Database;

use crate::preferences::valid_font_name;

/// The family names of `database`, as the CSS takes them.
pub fn families(database: &Database) -> Vec<String> {
    let mut names: Vec<String> = database
        .faces()
        .filter_map(|face| face.families.first())
        .map(|(name, _)| name.clone())
        .filter(|name| !name.starts_with('.') && is_stored_as_named(name))
        .collect();
    names.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
    names.dedup();
    names
}

/// Whether the preference keeps `name` as it is; the CSS would look for
/// another font under a trimmed one.
fn is_stored_as_named(name: &str) -> bool {
    valid_font_name(name).is_ok_and(|stored| stored == name)
}

/// The families installed on this system; reads the font files from disk.
pub fn system_families() -> Vec<String> {
    let mut database = Database::new();
    database.load_system_fonts();
    families(&database)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use fontdb::{FaceInfo, ID, Language, Source, Stretch, Style, Weight};

    use super::*;

    fn database(faces: &[(&str, Weight)]) -> Database {
        let mut database = Database::new();
        for &(family, weight) in faces {
            database.push_face_info(face(family, weight));
        }
        database
    }

    fn face(family: &str, weight: Weight) -> FaceInfo {
        FaceInfo {
            id: ID::dummy(),
            source: Source::Binary(Arc::new(Vec::<u8>::new())),
            index: 0,
            families: vec![(family.to_owned(), Language::English_UnitedStates)],
            post_script_name: String::new(),
            style: Style::Normal,
            weight,
            stretch: Stretch::Normal,
            monospaced: false,
        }
    }

    #[test]
    fn no_fonts_gives_an_empty_list() {
        let found = families(&database(&[]));

        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn families_come_in_alphabetical_order_ignoring_case() {
        let installed = ["noto Sans", "Zilla", "arial", "Noto Sans", "Courier"];
        let faces = installed.map(|family| (family, Weight::NORMAL));

        let found = families(&database(&faces));

        assert_eq!(
            found,
            ["arial", "Courier", "Noto Sans", "noto Sans", "Zilla"]
        );
    }

    #[test]
    fn a_family_with_several_styles_appears_once() {
        let faces = [
            ("Inter", Weight::NORMAL),
            ("Lora", Weight::NORMAL),
            ("Inter", Weight::BOLD),
        ];

        let found = families(&database(&faces));

        assert_eq!(found, ["Inter", "Lora"]);
    }

    #[test]
    fn hidden_families_are_left_out() {
        let faces = [(".SF NS", Weight::NORMAL), ("Inter", Weight::NORMAL)];

        let found = families(&database(&faces));

        assert_eq!(found, ["Inter"]);
    }

    #[test]
    fn families_the_preference_would_refuse_are_left_out() {
        let too_long = "a".repeat(101);
        let installed = ["", "Bad;Name", &too_long, " Padded ", "Inter"];
        let faces = installed.map(|family| (family, Weight::NORMAL));

        let found = families(&database(&faces));

        assert_eq!(found, ["Inter"]);
    }
}
