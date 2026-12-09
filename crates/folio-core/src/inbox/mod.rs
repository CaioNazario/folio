//! The inbox: the documents of the downloads folder, shown without making
//! it a workspace (spec 09, "Entrada").

mod changes;
mod chosen;
mod destination;
mod import;
mod list;
mod location;
mod move_in;
mod preview;
mod receive;
mod trash;
mod watch;

pub use changes::ListingTracker;
pub use chosen::InboxPick;
pub use import::ImportReport;
pub use list::{InboxDocument, list_inbox};
pub use location::{default_inbox_dir, inbox_is_hidden};
pub(crate) use move_in::check_plain_file_name;
pub use move_in::inbox_file;
pub use preview::{inbox_document_bytes, inbox_markdown_content, inbox_text_content};
pub use receive::receive_into_inbox;
pub use watch::{InboxWatcher, watch_inbox};
