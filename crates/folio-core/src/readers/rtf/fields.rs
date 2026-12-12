//! The fields of an RTF (spec 15): `HYPERLINK "address"` becomes a link
//! around the text of its `\fldrslt`; any other field is that text alone.

/// A field being read.
#[derive(Debug, Default)]
pub struct Field {
    /// The text of `\fldinst`.
    pub instruction: String,
    /// Whether its result is a link.
    pub link: bool,
}

impl Field {
    /// The address of a `HYPERLINK` to outside the document.
    pub fn target(&self) -> Option<String> {
        let rest = self.instruction.trim_start().strip_prefix("HYPERLINK")?;
        // `\l`: a link to a bookmark, which the model does not have.
        if rest.split_whitespace().any(|word| word == "\\l") {
            return None;
        }
        let rest = rest.trim_start();
        let target = match rest.strip_prefix('"') {
            Some(quoted) => quoted.split('"').next()?,
            None => rest.split_whitespace().next()?,
        };
        (!target.is_empty()).then(|| target.to_string())
    }
}
