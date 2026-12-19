//! A forward read of an XLSX part, element by element, that never holds the
//! part as a tree (spec 12, "Aparência (XLSX)").

use std::io::BufRead;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

/// How deep the elements of a part may nest.
const MAX_DEPTH: usize = 256;

/// The part is not XML, or is nested too deep, or is above a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Broken;

/// What reads the elements of a part, an empty one as an element that opens
/// and closes.
pub trait Visitor {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken>;

    fn close(&mut self, name: &str);

    /// The text of the current element, or a piece of it.
    fn text(&mut self, _text: &str) {}
}

/// Two visitors that read the same part in one pass.
impl<A: Visitor, B: Visitor> Visitor for (A, B) {
    fn open(&mut self, element: &BytesStart) -> Result<(), Broken> {
        self.0.open(element)?;
        self.1.open(element)
    }

    fn close(&mut self, name: &str) {
        self.0.close(name);
        self.1.close(name);
    }

    fn text(&mut self, text: &str) {
        self.0.text(text);
        self.1.text(text);
    }
}

/// Gives `visitor` every element of `source`, in order.
pub fn walk(source: impl BufRead, visitor: &mut impl Visitor) -> Result<(), Broken> {
    let mut reader = Reader::from_reader(source);
    reader.config_mut().expand_empty_elements = true;
    let (mut buf, mut depth) = (Vec::new(), 0);
    loop {
        let event = reader.read_event_into(&mut buf).map_err(|_| Broken)?;
        if event == Event::Eof {
            return Ok(());
        }
        depth = step(visitor, &event, depth)?;
        buf.clear();
    }
}

/// Hands `event` to `visitor`; the depth after it.
fn step(visitor: &mut impl Visitor, event: &Event, depth: usize) -> Result<usize, Broken> {
    match event {
        Event::Start(_) if depth >= MAX_DEPTH => Err(Broken),
        Event::Start(element) => visitor.open(element).map(|()| depth + 1),
        Event::End(element) => {
            visitor.close(element.local_name().as_ref());
            Ok(depth.saturating_sub(1))
        }
        Event::Text(text) => {
            visitor.text(&text.xml10_content());
            Ok(depth)
        }
        _ => Ok(depth),
    }
}

/// The value of the attribute `name` of `element`, whatever its prefix.
pub fn attribute(element: &BytesStart, name: &str) -> Option<String> {
    let found = element
        .attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == name)?;
    Some(found.value.into_owned())
}
