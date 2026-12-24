//! Where the destination of an outline entry points to.

use std::collections::HashMap;

use hayro_interpret::TransformExt;
use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::hayro_syntax::object::{
    Array, Dict, MaybeRef, Name, Object, ObjectIdentifier,
};
use hayro_interpret::hayro_syntax::page::Page;
use hayro_interpret::hayro_syntax::xref::XRef;
use hayro_interpret::kurbo::Affine;

use super::names::{self, Names};

/// What the destinations of a document are resolved against.
pub struct Destinations<'a> {
    xref: &'a XRef,
    names: Names<'a>,
    /// The `/Dests` dictionary of the catalog, read once.
    dests: Dict<'a>,
    /// The index of each page, by its object.
    pages: HashMap<ObjectIdentifier, usize>,
    /// From the coordinates of each page to those of its glyphs.
    transforms: Vec<Affine>,
}

/// The page and the height on it that a destination points to.
#[derive(Default)]
pub struct Target {
    pub page: Option<usize>,
    pub top: Option<f64>,
}

impl<'a> Destinations<'a> {
    pub fn new(pdf: &'a Pdf, catalog: &Dict<'a>) -> Self {
        let all = pdf.pages();
        let ids = all.iter().enumerate();
        Destinations {
            xref: pdf.xref(),
            names: names::flatten(catalog, pdf.xref()),
            dests: catalog.get::<Dict<'a>>(b"Dests").unwrap_or_default(),
            pages: ids
                .filter_map(|(index, page)| Some((page.raw().obj_id()?, index)))
                .collect(),
            transforms: all.iter().map(transform_of).collect(),
        }
    }

    /// Where `item` points to.
    pub fn target_of(&self, item: &Dict<'a>) -> Target {
        let Some(destination) = self.array_of(item) else {
            return Target::default();
        };
        let page = self.page_of(&destination);
        let top = page.and_then(|page| self.top_of(&destination, self.transforms[page]));
        Target { page, top }
    }

    /// The page of `destination`, from 0.
    fn page_of(&self, destination: &Array<'a>) -> Option<usize> {
        match destination.raw_iter().next()? {
            MaybeRef::Ref(page) => self.pages.get(&page.into()).copied(),
            MaybeRef::NotRef(Object::Number(index)) => self.numbered(index.as_i64()),
            MaybeRef::NotRef(_) => None,
        }
    }

    /// The height of `destination`, when its view gives one.
    fn top_of(&self, destination: &Array<'a>, transform: Affine) -> Option<f64> {
        let mut items = destination.raw_iter().skip(1);
        let view = self.resolved(&items.next()?)?.into_name()?;
        let mut number = || match self.resolved(&items.next()?)? {
            Object::Number(number) => Some(number.as_f64()),
            _ => None,
        };
        let (left, top) = match &*view {
            b"XYZ" => (number(), number()),
            b"FitH" | b"FitBH" => (None, number()),
            _ => return None,
        };
        height_of(transform, left, top)
    }

    fn resolved(&self, object: &MaybeRef<Object<'a>>) -> Option<Object<'a>> {
        match object {
            MaybeRef::Ref(reference) => self.xref.get::<Object<'a>>((*reference).into()),
            MaybeRef::NotRef(value) => Some(value.clone()),
        }
    }

    /// The destination of `item`, or of its action.
    fn array_of(&self, item: &Dict<'a>) -> Option<Array<'a>> {
        let destination = item
            .get::<Object<'a>>(b"Dest")
            .or_else(|| action_of(item))?;
        match destination {
            Object::Name(name) => self.named(&name),
            Object::String(name) => self.named(&name),
            other => other.into_array(),
        }
    }

    fn named(&self, name: &[u8]) -> Option<Array<'a>> {
        let value = match self.names.get(name) {
            Some(value) => self.resolved(value)?,
            None => self.dests.get::<Object<'a>>(name)?,
        };
        match value {
            Object::Dict(value) => value.get::<Array<'a>>(b"D"),
            other => other.into_array(),
        }
    }

    fn numbered(&self, index: i64) -> Option<usize> {
        let index = usize::try_from(index).ok()?;
        (index < self.transforms.len()).then_some(index)
    }
}

/// The destination of the `GoTo` action of `item`.
fn action_of<'a>(item: &Dict<'a>) -> Option<Object<'a>> {
    let action = item.get::<Dict<'a>>(b"A")?;
    let kind = action.get::<Name<'a>>(b"S")?;
    if &*kind != b"GoTo" {
        return None;
    }
    action.get::<Object<'a>>(b"D")
}

/// The transform `glyphs.rs` places the glyphs of `page` with.
fn transform_of(page: &Page<'_>) -> Affine {
    page.initial_transform(true).to_kurbo()
}

/// The height of the point (`left`, `top`) under `transform`. A page turned
/// a quarter takes it from `left`, an upright one from `top`; `None` when
/// the number it comes from is missing.
fn height_of(transform: Affine, left: Option<f64>, top: Option<f64>) -> Option<f64> {
    let [_, from_left, _, from_top, _, offset] = transform.as_coeffs();
    let term = |factor: f64, value: Option<f64>| match factor == 0.0 {
        true => Some(0.0),
        false => value.map(|value| factor * value),
    };
    Some(offset + term(from_left, left)? + term(from_top, top)?)
}
