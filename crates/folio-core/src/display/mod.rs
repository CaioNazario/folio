//! What the core hands the Reader to show each format (spec 07,
//! "Exibição"). The webview renders; the core only prepares the content.

mod bytes;
mod headings;
mod image_files;
mod images;
mod links;
mod markdown;
mod properties;
mod text;
mod view;
mod workspace;

pub(crate) use bytes::reader_bytes;
pub(crate) use image_files::{ImageResolver, outside_workspace_image};
pub use links::{ExternalLinkPrompt, LinkTarget, external_link_host};
pub use markdown::MarkdownContent;
pub(crate) use markdown::markdown_display;
pub use properties::DocumentProperties;
pub use text::{DISPLAY_TEXT_LIMIT, DisplayText, display_text};
pub use view::DocumentView;
