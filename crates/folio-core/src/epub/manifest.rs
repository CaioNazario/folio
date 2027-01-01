//! The manifest of an OPF: its items by id, and the chapter each one stands
//! for (spec 14, "Pacote").

use std::collections::HashMap;
use std::rc::Rc;

use super::package::{folder_segments, resolve};
use crate::readers::Element;

const CHAPTER_TYPES: [&str; 2] = ["application/xhtml+xml", "image/svg+xml"];

pub struct Manifest<'a> {
    /// The items by id; of a repeated id, the first.
    items: HashMap<&'a str, &'a Element>,
    /// The path of the chapter each item already followed stands for.
    chapters: HashMap<&'a str, Option<Rc<str>>>,
    /// The folder of the OPF, which the `href`s are relative to, without its
    /// empty segments: they would be skipped again for each `href`.
    base: String,
    /// The items looked at while following `fallback` chains.
    #[cfg(test)]
    steps: usize,
}

impl<'a> Manifest<'a> {
    pub fn new(items: &[&'a Element], opf_path: &'a str) -> Self {
        let mut by_id = HashMap::new();
        for item in items {
            if let Some(id) = item.attribute("id") {
                by_id.entry(id).or_insert(*item);
            }
        }
        Self {
            items: by_id,
            chapters: HashMap::new(),
            base: folder_segments(opf_path).map(|s| format!("{s}/")).collect(),
            #[cfg(test)]
            steps: 0,
        }
    }

    /// The path of the chapter item `id` stands for: its own, or that of the
    /// first of its `fallback` chain that a chapter can show. Each item is
    /// followed, and its `href` resolved, once.
    pub fn chapter_path(&mut self, id: &'a str) -> Option<Rc<str>> {
        let mut walked = Vec::new();
        let path = self.follow(id, &mut walked);
        for id in walked {
            self.chapters.insert(id, path.clone());
        }
        path
    }

    /// Follows the chain from `id` into `walked`, up to a chapter or an item
    /// already followed.
    fn follow(&mut self, mut id: &'a str, walked: &mut Vec<&'a str>) -> Option<Rc<str>> {
        loop {
            if let Some(known) = self.chapters.get(id) {
                return known.clone();
            }
            let item = *self.items.get(id)?;
            // Until the chain ends, a loop back to `item` finds nothing.
            self.chapters.insert(id, None);
            walked.push(id);
            #[cfg(test)]
            {
                self.steps += 1;
            }
            if shows_chapter(item) {
                let href = item.attribute("href")?;
                return resolve(&self.base, href).map(Rc::from);
            }
            id = item.attribute("fallback")?;
        }
    }
}

/// XHTML or SVG.
fn shows_chapter(item: &Element) -> bool {
    item.attribute("media-type")
        .is_some_and(|t| CHAPTER_TYPES.contains(&t))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, media_type: &str, fallback: &str) -> Element {
        let attributes = [
            ("id", id),
            ("href", "c.xhtml"),
            ("media-type", media_type),
            ("fallback", fallback),
        ];
        Element {
            name: "item".into(),
            attributes: attributes.map(|(n, v)| (n.into(), v.into())).to_vec(),
            children: Vec::new(),
        }
    }

    /// `i0` falls back to `i1`, and so on up to `i999`, the only XHTML; `a`
    /// and `b` fall back to each other.
    fn chain_and_loop() -> Vec<Element> {
        let links = (0..999).map(|n| item(&format!("i{n}"), "x", &format!("i{}", n + 1)));
        let end = item("i999", "application/xhtml+xml", "");
        let cycle = [item("a", "x", "b"), item("b", "x", "a")];
        links.chain([end]).chain(cycle).collect()
    }

    #[test]
    fn a_long_fallback_chain_is_followed_once() {
        let items = chain_and_loop();
        let items: Vec<&Element> = items.iter().collect();
        let mut manifest = Manifest::new(&items, "content.opf");
        let ids: Vec<String> = (0..1000).map(|n| format!("i{n}")).collect();

        let chain = ids.iter().filter_map(|id| manifest.chapter_path(id));
        let chain: Vec<Rc<str>> = chain.collect();

        assert_eq!(chain, vec![Rc::from("c.xhtml"); 1000]);
        assert_eq!(manifest.steps, 1000);
    }

    #[test]
    fn a_fallback_loop_gives_no_chapter() {
        let items = chain_and_loop();
        let items: Vec<&Element> = items.iter().collect();
        let mut manifest = Manifest::new(&items, "content.opf");

        let looped = ["a", "b", "a"].map(|id| manifest.chapter_path(id));

        assert_eq!(looped, [None, None, None]);
    }

    #[test]
    fn a_long_href_listed_many_times_is_resolved_once() {
        let mut long = item("a", "application/xhtml+xml", "");
        long.attributes[1].1 = format!("{}c.xhtml", "./".repeat(1000));
        let mut manifest = Manifest::new(&[&long], "content.opf");

        let paths = [(); 3].map(|()| manifest.chapter_path("a").unwrap());

        // A `href` resolved again would give another allocation.
        let same = paths.iter().all(|path| Rc::ptr_eq(path, &paths[0]));
        assert_eq!((same, &*paths[0]), (true, "c.xhtml"));
    }

    #[test]
    fn the_folder_of_the_opf_is_shortened_once() {
        let manifest = Manifest::new(&[], "//a///.//..//b//content.opf");

        assert_eq!(manifest.base, "a/./../b/");
    }
}
