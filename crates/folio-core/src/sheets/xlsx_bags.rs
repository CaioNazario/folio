//! The feature property bags of an XLSX, which tell a check box from a
//! plain boolean (spec 12, "Aparência (XLSX)").

use std::io::BufRead;

use quick_xml::events::BytesStart;

use super::xlsx_xml::{Broken, Visitor, attribute, walk};

/// The bags of `featurePropertyBag.xml`, by their position from 0.
#[derive(Debug, Default)]
pub struct FeatureBags {
    bags: Vec<Bag>,
    reading: Reading,
}

#[derive(Debug, Default)]
struct Bag {
    kind: String,
    /// The bags it points to, by the `k` of the reference.
    refs: Vec<(String, usize)>,
    /// The bags of its list `MappedFeaturePropertyBags`.
    mapped: Vec<usize>,
}

/// Which `bagId` is being read.
#[derive(Debug, Default)]
struct Reading {
    list: bool,
    key: Option<String>,
    id: bool,
}

impl FeatureBags {
    /// Reads `featurePropertyBag.xml` from `source`.
    pub fn read(source: impl BufRead) -> Result<Self, Broken> {
        let mut bags = Self::default();
        walk(source, &mut bags)?;
        Ok(bags)
    }

    /// Whether the cell format complement `index` ends in a check box:
    /// complements, then the complement, its controls and the control of the
    /// cell. A missing link is not a check box.
    pub fn is_checkbox(&self, index: usize) -> bool {
        self.checkbox_at(index).is_some()
    }

    fn checkbox_at(&self, index: usize) -> Option<()> {
        let complements = self.bags.iter().find(|bag| bag.kind == "XFComplements")?;
        let complement = self.of_kind(*complements.mapped.get(index)?, "XFComplement")?;
        let controls = self.follow(complement, "XFControls", "XFControls")?;
        self.follow(controls, "CellControl", "Checkbox").map(|_| ())
    }

    /// The bag `bag` points to by `key`, when it is of `kind`.
    fn follow(&self, bag: &Bag, key: &str, kind: &str) -> Option<&Bag> {
        let (_, id) = bag.refs.iter().find(|(k, _)| k == key)?;
        self.of_kind(*id, kind)
    }

    fn of_kind(&self, id: usize, kind: &str) -> Option<&Bag> {
        self.bags.get(id).filter(|bag| bag.kind == kind)
    }
}

impl Visitor for FeatureBags {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        match element.local_name().as_ref() {
            "bag" => self.bags.push(Bag {
                kind: attribute(element, "type").unwrap_or_default(),
                ..Bag::default()
            }),
            "a" => {
                let list = attribute(element, "k");
                self.reading.list = list.as_deref() == Some("MappedFeaturePropertyBags");
            }
            "bagId" => {
                self.reading.key = attribute(element, "k");
                self.reading.id = true;
            }
            _ => {}
        }
        Ok(())
    }

    fn close(&mut self, name: &str) {
        match name {
            "bagId" => {
                self.reading = Reading {
                    list: self.reading.list,
                    ..Reading::default()
                }
            }
            "a" => self.reading.list = false,
            _ => {}
        }
    }

    fn text(&mut self, text: &str) {
        let (Some(bag), true, Ok(id)) =
            (self.bags.last_mut(), self.reading.id, text.trim().parse())
        else {
            return;
        };
        match self.reading.key.take() {
            Some(key) => bag.refs.push((key, id)),
            None if self.reading.list => bag.mapped.push(id),
            None => {}
        }
    }
}
