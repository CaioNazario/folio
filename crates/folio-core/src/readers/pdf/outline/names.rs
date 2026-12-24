//! The named destinations of a document.

use std::collections::HashMap;

use hayro_interpret::hayro_syntax::object::{Array, Dict, MaybeRef, Object};
use hayro_interpret::hayro_syntax::xref::XRef;

use super::links::Links;

/// What goes past it is ignored.
const MAX_NAMES: usize = 100_000;

/// Each name of the name tree and the object it stands for.
pub type Names<'a> = HashMap<Vec<u8>, MaybeRef<Object<'a>>>;

/// The `/Names/Dests` tree of `catalog`, flattened.
pub fn flatten<'a>(catalog: &Dict<'a>, xref: &'a XRef) -> Names<'a> {
    let root = catalog
        .get::<Dict<'a>>(b"Names")
        .and_then(|names| names.get::<Dict<'a>>(b"Dests"));
    let mut pending: Vec<Dict<'a>> = root.into_iter().collect();
    let mut names = Names::new();
    let mut links = Links::new(xref);
    while let Some(node) = pending.pop().filter(|_| names.len() < MAX_NAMES) {
        add_names(&node, &mut names);
        let kids = node.get::<Array<'a>>(b"Kids");
        for kid in kids.iter().flat_map(|kids| kids.raw_iter()) {
            pending.extend(as_dict(kid).and_then(|kid| links.follow(kid)));
        }
    }
    names
}

/// The `/Names` of a leaf: each name followed by its value.
fn add_names<'a>(node: &Dict<'a>, names: &mut Names<'a>) {
    let Some(pairs) = node.get::<Array<'a>>(b"Names") else {
        return;
    };
    let mut items = pairs.raw_iter();
    while let (Some(name), Some(value)) = (items.next(), items.next()) {
        let MaybeRef::NotRef(Object::String(name)) = name else {
            continue;
        };
        if names.len() >= MAX_NAMES {
            return;
        }
        names.insert(name.to_vec(), value);
    }
}

/// A link of an array, when it can stand for a dictionary.
pub fn as_dict<'a>(item: MaybeRef<Object<'a>>) -> Option<MaybeRef<Dict<'a>>> {
    match item {
        MaybeRef::Ref(reference) => Some(MaybeRef::Ref(reference)),
        MaybeRef::NotRef(value) => value.into_dict().map(MaybeRef::NotRef),
    }
}
