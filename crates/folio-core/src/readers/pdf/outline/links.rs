//! Following the links of the trees of a PDF, each object only once: a
//! hostile file can link them in a loop.

use std::collections::HashSet;

use hayro_interpret::hayro_syntax::object::{Dict, MaybeRef, ObjectIdentifier};
use hayro_interpret::hayro_syntax::xref::XRef;

pub struct Links<'a> {
    xref: &'a XRef,
    seen: HashSet<ObjectIdentifier>,
}

impl<'a> Links<'a> {
    pub fn new(xref: &'a XRef) -> Self {
        Links {
            xref,
            seen: HashSet::new(),
        }
    }

    /// The dictionary behind `link`, unless it was already followed.
    pub fn follow(&mut self, link: MaybeRef<Dict<'a>>) -> Option<Dict<'a>> {
        let reference = match link {
            MaybeRef::NotRef(dict) => return Some(dict),
            MaybeRef::Ref(reference) => ObjectIdentifier::from(reference),
        };
        if !self.seen.insert(reference) {
            return None;
        }
        self.xref.get::<Dict<'a>>(reference)
    }
}
