//! The stylesheet of the book: structure only, no font nor text color, so
//! the reader's own choices show (spec 08, "PDF → EPUB").

pub const CSS: &str = "\
pre, code { font-family: monospace; font-variant-ligatures: none; }
pre {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  text-align: left;
  hyphens: none;
  border: 1px solid rgba(128,128,128,.5);
  padding: 0.5em;
}
img { max-width: 100%; }
figure { margin: 0; break-inside: avoid; }
figcaption, details { margin: 1em 0; }
table { border-collapse: collapse; margin: 1em 0; }
td, th { border: 1px solid rgba(128,128,128,.5); padding: 0.25em 0.5em; vertical-align: top; }
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stylesheet_draws_the_borders_of_table_cells() {
        let cells = CSS.lines().find(|line| line.starts_with("td, th {"));

        assert_eq!(
            cells,
            Some(
                "td, th { border: 1px solid rgba(128,128,128,.5); padding: 0.25em 0.5em; vertical-align: top; }"
            )
        );
    }
}
