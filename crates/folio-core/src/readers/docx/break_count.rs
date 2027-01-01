//! The page breaks of a `document.xml`, counted in sequence: the metadata is
//! read in the background, and a tree costs memory for every element.

use std::io::BufRead;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use super::inlines::is_page_break;
use super::xml::{Budget, MAX_DEPTH, element_of, failed, resolve};
use crate::readers::ReadError;

/// The page breaks below the root of `source`, failing on the XML that the
/// tree parser fails on, and on a tag of more than `max_tag_nodes` nodes.
pub fn count_page_breaks(source: impl BufRead, max_tag_nodes: usize) -> Result<u32, ReadError> {
    let mut reader = Reader::from_reader(source);
    let mut event = Vec::new();
    let mut tally = Tally {
        max_tag_nodes,
        ..Tally::default()
    };
    loop {
        match reader.read_event_into(&mut event).map_err(failed)? {
            Event::Start(start) => tally.open(&start)?,
            Event::Empty(start) => tally.element(&start)?,
            Event::End(_) => tally.close()?,
            Event::GeneralRef(reference) => drop(resolve(&reference, None)?),
            Event::Eof => return tally.total(),
            _ => {}
        }
        event.clear();
    }
}

#[derive(Default)]
struct Tally {
    /// The elements still open.
    depth: usize,
    /// Whether the root element ended: what follows it is not in the tree.
    root_ended: bool,
    breaks: u32,
    /// The most nodes of one tag: its element and its attributes.
    max_tag_nodes: usize,
}

impl Tally {
    /// Counts the element `start` opens; one with no content ends here.
    fn element(&mut self, start: &BytesStart) -> Result<(), ReadError> {
        // Of the attributes, only the first `type` is kept: a tag may carry
        // millions of them.
        let mut kept = false;
        let only_type = |key: &str| key == "type" && !std::mem::replace(&mut kept, true);
        let element = element_of(start, None, &mut Budget::new(self.max_tag_nodes), only_type)?;
        if self.depth > 0 && !self.root_ended && is_page_break(&element) {
            self.breaks = self.breaks.saturating_add(1);
        }
        self.root_ended |= self.depth == 0;
        Ok(())
    }

    fn open(&mut self, start: &BytesStart) -> Result<(), ReadError> {
        let root_ended = self.root_ended;
        self.element(start)?;
        if self.depth >= MAX_DEPTH {
            return Err(ReadError::Failed("nested too deep".into()));
        }
        // An element that opens at the top has not ended yet.
        self.root_ended = root_ended;
        self.depth += 1;
        Ok(())
    }

    fn close(&mut self) -> Result<(), ReadError> {
        let depth = self.depth.checked_sub(1);
        self.depth = depth.ok_or_else(|| ReadError::Failed("unbalanced end tag".into()))?;
        self.root_ended |= self.depth == 0;
        Ok(())
    }

    fn total(&self) -> Result<u32, ReadError> {
        if self.depth != 0 {
            return Err(ReadError::Failed("unclosed element".into()));
        }
        if !self.root_ended {
            return Err(ReadError::Failed("no root element".into()));
        }
        Ok(self.breaks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_with_too_many_attributes_is_refused() {
        // The element and its attributes are each a node.
        let tag = |attributes: usize| {
            let attributes: String = (0..attributes).map(|n| format!(" a{n}=''")).collect();
            format!("<d><p{attributes}/></d>")
        };

        let read = [9, 10].map(|count| count_page_breaks(tag(count).as_bytes(), 10));

        let refused = Err(ReadError::Failed("too many XML nodes".into()));
        assert_eq!(read, [Ok(0), refused]);
    }
}
