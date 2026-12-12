//! The lists of an RTF (spec 15, "Do RTF ao modelo de documento"): the
//! `\listtable`, the `\listoverridetable` and where a paragraph sits.

use std::collections::HashMap;

use crate::readers::Numbered;

/// The kind of each level of each list, and the list behind each `\lsN`.
#[derive(Debug, Default)]
pub struct Lists {
    /// The `\levelnfcN` of each level, by `\listid`.
    lists: HashMap<i32, Vec<i32>>,
    /// The `\listid` of each `\lsN`.
    overrides: HashMap<i32, i32>,
    /// The levels of the list being declared.
    levels: Vec<i32>,
    /// The `\listid` of the override being declared.
    override_list: Option<i32>,
}

/// `\levelnfcN` of a bullet and of no number at all.
const UNORDERED: [i32; 2] = [23, 255];

impl Lists {
    /// A word of the `\listtable`.
    pub fn table_word(&mut self, name: &str, param: Option<i32>) {
        match (name, param) {
            ("list", _) => self.levels.clear(),
            ("listlevel", _) => self.levels.push(0),
            ("levelnfc", Some(nfc)) => {
                if let Some(level) = self.levels.last_mut() {
                    *level = nfc;
                }
            }
            ("listid", Some(id)) => _ = self.lists.insert(id, self.levels.clone()),
            _ => {}
        }
    }

    /// A word of the `\listoverridetable`.
    pub fn override_word(&mut self, name: &str, param: Option<i32>) {
        match (name, param) {
            ("listid", id) => self.override_list = id,
            ("ls", Some(ls)) => {
                if let Some(list) = self.override_list {
                    self.overrides.insert(ls, list);
                }
            }
            _ => {}
        }
    }

    /// Where a paragraph with `\lsN` and `\ilvlN` sits.
    pub fn numbered(&self, ls: i32, level: u8) -> Numbered {
        let list = self.overrides.get(&ls).and_then(|id| self.lists.get(id));
        let nfc = list.and_then(|levels| levels.get(usize::from(level)));
        Numbered {
            level,
            ordered: !nfc.is_some_and(|nfc| UNORDERED.contains(nfc)),
        }
    }
}
