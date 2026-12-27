//! A bound on how deep a front matter nests: saphyr builds, drops and converts
//! its tree with one call per level, and a few kilobytes overflow the stack.
//! Counted on the parser's events, which it produces without recursion.

use std::collections::HashMap;

use saphyr_parser::{Event, Parser};

use super::depth::MAX_DEPTH;

/// The sequences and mappings open at one point of the stream.
#[derive(Default)]
struct Nesting {
    /// Anchor of each open one, and the tallest child seen in it.
    open: Vec<(usize, usize)>,
    /// Levels of each anchored node: an alias repeats them.
    anchors: HashMap<usize, usize>,
}

impl Nesting {
    /// Takes `event` in; returns the depth it reaches.
    fn read(&mut self, event: Event<'_>) -> usize {
        match event {
            Event::SequenceStart(anchor, _) | Event::MappingStart(anchor, _) => {
                self.open.push((anchor, 0));
                self.open.len()
            }
            Event::SequenceEnd | Event::MappingEnd => self.close(),
            Event::Alias(anchor) => {
                let height = self.anchors.get(&anchor).copied().unwrap_or(0);
                self.hold(height)
            }
            _ => 0,
        }
    }

    fn close(&mut self) -> usize {
        let Some((anchor, tallest)) = self.open.pop() else {
            return 0;
        };
        // The parser numbers anchors from 1: 0 is none.
        if anchor > 0 {
            self.anchors.insert(anchor, tallest + 1);
        }
        self.hold(tallest + 1)
    }

    /// Records a child of `height` levels in the innermost open node.
    fn hold(&mut self, height: usize) -> usize {
        let depth = self.open.len() + height;
        if let Some((_, tallest)) = self.open.last_mut() {
            *tallest = (*tallest).max(height);
        }
        depth
    }
}

/// Whether the YAML in `yaml` nests past [`MAX_DEPTH`]. Invalid YAML is judged
/// up to its error, which is as far as the loader builds it.
pub fn nests_too_deep(yaml: &str) -> bool {
    let mut nesting = Nesting::default();
    Parser::new_from_str(yaml)
        .map_while(Result::ok)
        .any(|(event, _)| nesting.read(event) > MAX_DEPTH)
}
