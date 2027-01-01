//! The list kinds of `numbering.xml`: each `w:num` points to an abstract
//! numbering whose levels say whether they are bulleted or numbered.

use std::collections::HashMap;

use super::xml::Element;

/// Whether each level of each list is ordered. The levels stay with the
/// definition: any number of lists may share one.
#[derive(Debug, Default)]
pub struct Numbering {
    /// The definition of each list, by list id.
    definitions: HashMap<String, String>,
    /// The levels of each definition, by its id.
    levels: HashMap<String, Levels>,
}

impl Numbering {
    /// The numbering of the `w:numbering` element; empty without the part.
    pub fn of(numbering: Option<&Element>) -> Self {
        let Some(numbering) = numbering else {
            return Self::default();
        };
        let levels = abstract_levels(numbering);
        let definitions = numbering
            .elements()
            .filter(|element| element.name == "num")
            .filter_map(|num| Some((num.attribute("numId")?, abstract_of(num)?)))
            .filter(|(_, definition)| levels.contains_key(*definition))
            .map(|(id, definition)| (id.to_string(), definition.to_string()))
            .collect();
        Self {
            definitions,
            levels,
        }
    }

    /// Whether level `level` of the list `num_id` is numbered; unknown
    /// lists are bulleted.
    pub fn is_ordered(&self, num_id: &str, level: u8) -> bool {
        let definition = self.definitions.get(num_id);
        let levels = definition.and_then(|id| self.levels.get(id));
        levels
            .and_then(|levels| levels.get(&level))
            .copied()
            .unwrap_or(false)
    }

    /// How many level entries the table holds.
    #[cfg(test)]
    fn stored_levels(&self) -> usize {
        self.levels.values().map(HashMap::len).sum()
    }
}

type Levels = HashMap<u8, bool>;

/// The levels of each `w:abstractNum`, by its id.
fn abstract_levels(numbering: &Element) -> HashMap<String, Levels> {
    let abstracts = numbering
        .elements()
        .filter(|element| element.name == "abstractNum");
    abstracts
        .filter_map(|abs| {
            let id = abs.attribute("abstractNumId")?;
            Some((id.to_string(), levels_of(abs)))
        })
        .collect()
}

/// The id of the definition the list `num` uses.
fn abstract_of(num: &Element) -> Option<&str> {
    num.child("abstractNumId")?.attribute("val")
}

fn levels_of(abs: &Element) -> Levels {
    let levels = abs.elements().filter(|element| element.name == "lvl");
    levels
        .filter_map(|lvl| {
            let level = lvl.attribute("ilvl")?.parse().ok()?;
            let format = lvl.child("numFmt").and_then(|fmt| fmt.attribute("val"));
            Some((level, !matches!(format, Some("bullet" | "none") | None)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::test_docx;
    use super::super::xml::parse;
    use super::*;

    #[test]
    fn lists_that_share_a_definition_keep_its_levels_once() {
        let shared = r#"<w:num w:numId="3"><w:abstractNumId w:val="20"/></w:num></w:numbering>"#;
        let part = test_docx::numbering().replace("</w:numbering>", shared);

        let numbering = Numbering::of(Some(&parse(&part).unwrap()));

        let ordered = ["1", "2", "3", "4"].map(|id| numbering.is_ordered(id, 2));
        assert_eq!(ordered, [false, true, true, false]);
        // Two definitions of three levels, whatever the lists using them.
        assert_eq!(numbering.stored_levels(), 6);
    }
}
