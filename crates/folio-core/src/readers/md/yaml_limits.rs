//! The bounds on a front matter, checked before saphyr loads it. It builds,
//! drops and converts its tree with one call per level, so a few kilobytes of
//! nesting overflow the stack; and it copies each anchored node, once for the
//! anchor and once per alias, its tag included, and the prefix of a `%TAG`
//! handle on every node that uses it, so a small file takes all the memory. All are counted on the
//! parser's events, which it produces without recursion.

use std::collections::HashMap;

use saphyr_parser::{Event, Parser, Tag};

use super::depth::MAX_DEPTH;

/// Bytes a front matter may repeat through anchors, aliases and tag handles.
/// Without them it is as large as written, whatever that is.
const MAX_REPEATED: usize = 1024 * 1024;

/// How much one node takes: levels, and bytes of text and tags plus one per
/// node.
#[derive(Clone, Copy, Default)]
struct Extent {
    height: usize,
    size: usize,
}

/// The sequences and mappings open at one point of the stream.
#[derive(Default)]
struct Nesting {
    /// Anchor of each open one, and what its children take so far: the
    /// tallest of them, and the sum of their sizes.
    open: Vec<(usize, Extent)>,
    /// What each anchored node takes: an alias repeats it.
    anchors: HashMap<usize, Extent>,
    /// Bytes copied by anchors, aliases and tag handles.
    repeated: usize,
}

impl Nesting {
    /// Takes `event` in; returns the depth it reaches.
    fn read(&mut self, event: Event<'_>) -> usize {
        match event {
            Event::SequenceStart(anchor, tag) | Event::MappingStart(anchor, tag) => {
                // The loader drops a core schema tag of a list or a map.
                let kept = tag.as_deref().filter(|tag| !tag.is_yaml_core_schema());
                let size = self.count_tag(kept);
                self.open.push((anchor, Extent { height: 0, size }));
                self.open.len()
            }
            Event::SequenceEnd | Event::MappingEnd => self.close(),
            Event::Scalar(text, _, anchor, tag) => {
                let size = text.len() + 1 + self.count_tag(tag.as_deref());
                self.node(anchor, Extent { height: 0, size })
            }
            Event::Alias(anchor) => self.alias(anchor),
            _ => 0,
        }
    }

    /// What `tag` adds to the size of its node: every copy of the node takes
    /// the handle and the suffix. Written once, only the prefix of a handle of
    /// the file is repeated by the node itself; the `!!` one is 18 bytes.
    fn count_tag(&mut self, tag: Option<&Tag>) -> usize {
        let Some(tag) = tag else {
            return 0;
        };
        if !tag.is_yaml_core_schema() {
            self.repeated += tag.handle.len();
        }
        tag.handle.len() + tag.suffix.len()
    }

    fn close(&mut self) -> usize {
        let Some((anchor, children)) = self.open.pop() else {
            return 0;
        };
        let extent = Extent {
            height: children.height + 1,
            size: children.size + 1,
        };
        self.node(anchor, extent)
    }

    /// A node written here; the loader keeps a copy of an anchored one.
    fn node(&mut self, anchor: usize, extent: Extent) -> usize {
        // The parser numbers anchors from 1: 0 is none.
        if anchor > 0 {
            self.anchors.insert(anchor, extent);
            self.repeated += extent.size;
        }
        self.hold(extent)
    }

    fn alias(&mut self, anchor: usize) -> usize {
        let extent = self.anchors.get(&anchor).copied().unwrap_or_default();
        self.repeated += extent.size;
        self.hold(extent)
    }

    /// Records a child in the innermost open node.
    fn hold(&mut self, child: Extent) -> usize {
        let depth = self.open.len() + child.height;
        if let Some((_, children)) = self.open.last_mut() {
            children.height = children.height.max(child.height);
            children.size += child.size;
        }
        depth
    }
}

/// Whether the YAML in `yaml` nests past [`MAX_DEPTH`] or repeats more than
/// [`MAX_REPEATED`]. Invalid YAML is judged up to its error, which is as far
/// as the loader builds it.
pub fn exceeds_limits(yaml: &str) -> bool {
    let mut nesting = Nesting::default();
    Parser::new_from_str(yaml)
        .map_while(Result::ok)
        .any(|(event, _)| nesting.read(event) > MAX_DEPTH || nesting.repeated > MAX_REPEATED)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether each size of the `yaml` built from it is past the limits.
    fn past<const N: usize>(sizes: [usize; N], yaml: impl Fn(usize) -> String) -> [bool; N] {
        sizes.map(|size| exceeds_limits(&yaml(size)))
    }

    #[test]
    fn nesting_past_the_depth_limit_exceeds_it() {
        let nested = |levels| format!("a: {}{}\n", "[".repeat(levels), "]".repeat(levels));

        // The mapping around the sequences is a level too.
        assert_eq!(past([MAX_DEPTH - 1, MAX_DEPTH], nested), [false, true]);
    }

    #[test]
    fn repeated_aliases_past_the_size_limit_are_ignored() {
        // Each copy of the string weighs 1 KiB, and the loader keeps one for
        // the anchor: 1023 aliases make 1 MiB, the limit.
        let repeated = |aliases| {
            let text = "a".repeat(1023);
            format!("a: &a \"{text}\"\nb: [{}]\n", "*a,".repeat(aliases))
        };

        assert_eq!(past([1023, 1024], repeated), [false, true]);
    }

    #[test]
    fn core_tags_copied_by_aliases_past_the_size_limit_are_ignored() {
        // The loader keeps the `!!` tag of a scalar, so a copy takes it too:
        // the 18 bytes of the handle, the suffix and `x` make 1 KiB.
        let tagged = |aliases| {
            let suffix = "s".repeat(1004);
            format!("a: &a !!{suffix} x\nb: [{}]\n", "*a,".repeat(aliases))
        };

        assert_eq!(past([1023, 1024], tagged), [false, true]);
    }

    #[test]
    fn aliased_collections_past_the_size_limit_are_ignored() {
        // The list and the map each weigh 1 KiB, nearly all of it in what they
        // hold: with the copy for the anchor, 1023 aliases make 1 MiB.
        let aliased = |collection: String| {
            move |aliases| format!("a: &a {collection}\nb: [{}]\n", "*a,".repeat(aliases))
        };
        let list = aliased(format!("[{}]", "a".repeat(1022)));
        let map = aliased(format!("{{k: {}}}", "a".repeat(1020)));

        assert_eq!(past([1023, 1024], list), [false, true]);
        assert_eq!(past([1023, 1024], map), [false, true]);
    }

    #[test]
    fn tag_prefixes_copied_past_the_size_limit_are_ignored() {
        // Each node tagged with the handle copies its 1 KiB prefix: 1024 copies
        // make 1 MiB, the limit.
        let tagged = |nodes| {
            let prefix = format!("tag:{}", "p".repeat(1020));
            format!(
                "%TAG !e! {prefix}\n--- #\nb: [{}]\n",
                "!e!x a,".repeat(nodes)
            )
        };

        assert_eq!(past([1024, 1025], tagged), [false, true]);
    }

    #[test]
    fn common_tags_do_not_count_against_the_size_limit() {
        // 120 thousand `!!str` and `!local` nodes: counting their whole tags
        // would pass 1 MiB.
        let tagged = |pairs| format!("b: [{}]\n", "!!str a, !local b,".repeat(pairs));

        assert_eq!(past([60_000], tagged), [false]);
    }

    #[test]
    fn tag_suffixes_copied_by_aliases_past_the_size_limit_are_ignored() {
        // The anchored node weighs 1 KiB, nearly all of it the suffix, and is
        // copied once for the anchor: 1023 aliases make 1 MiB, the limit.
        let tagged = |aliases: usize| {
            let suffix = "s".repeat(1022);
            format!("a: &a !<{suffix}> x\nb: [{}]\n", "*a,".repeat(aliases))
        };

        assert_eq!(past([1023, 1024], tagged), [false, true]);
    }
}
