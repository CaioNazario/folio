//! Text as it goes into the XML of the package.

use quick_xml::escape::escape;

/// `text` escaped for an element or an attribute. A character XML 1.0
/// forbids would make the whole file unreadable: it becomes `U+FFFD`.
pub fn xml(text: &str) -> String {
    let allowed: String = text.chars().map(allowed).collect();
    escape(allowed.as_str()).into_owned()
}

fn allowed(c: char) -> char {
    match c {
        '\t' | '\n' | '\r' => c,
        '\0'..='\x1f' | '\u{fffe}' | '\u{ffff}' => '\u{fffd}',
        _ => c,
    }
}
