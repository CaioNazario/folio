//! What the core hands the Reader to show each format (spec 07,
//! "Exibição"). The webview renders; the core only prepares the content.

mod bytes;
mod headings;
mod image_files;
mod images;
mod links;
mod markdown;
mod model;
mod odt;
mod properties;
mod rtf;
mod text;
mod view;
mod workspace;

pub(crate) use bytes::reader_bytes;
pub(crate) use image_files::{
    DOCUMENT_IMAGES_LIMIT, IMAGE_LIMIT, ImageResolver, outside_workspace_image,
};
pub(crate) use images::{MARKER_SCHEME, MarkedImage, marker, replace_markers};
pub use links::{ExternalLinkPrompt, LinkTarget, external_link_host};
pub use markdown::MarkdownContent;
pub(crate) use markdown::{ImageOutcome, Unshown, markdown_display};
pub(crate) use odt::odt_display;
pub use properties::DocumentProperties;
pub(crate) use rtf::rtf_display;
pub use text::{DISPLAY_TEXT_LIMIT, DisplayText, display_text};
pub use view::DocumentView;
