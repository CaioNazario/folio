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
";
