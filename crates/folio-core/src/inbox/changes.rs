//! Whether a new listing of the inbox is worth telling the UI about
//! (spec 09, "Atualização ao vivo").

use super::InboxDocument;

/// The last listing the UI got. Each batch of filesystem events relists
/// the folder, and only a listing that differs reaches the UI.
#[derive(Debug, Default)]
pub struct ListingTracker {
    last: Vec<InboxDocument>,
}

impl ListingTracker {
    /// Starts from the listing the UI already has.
    pub fn new(last: Vec<InboxDocument>) -> Self {
        Self { last }
    }

    /// Keeps `listing` and says whether it differs from the one before.
    pub fn update(&mut self, listing: Vec<InboxDocument>) -> bool {
        let changed = listing != self.last;
        self.last = listing;
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::Format;

    fn doc(name: &str) -> InboxDocument {
        InboxDocument {
            file_name: name.as_bytes().to_vec(),
            name: name.to_string(),
            format: Format::Pdf,
            valid: true,
            protected: false,
            size: 10,
            modified_at: 1_000,
        }
    }

    #[test]
    fn inbox_change_is_reported_when_listing_differs() {
        let mut tracker = ListingTracker::new(vec![doc("Edital.pdf")]);

        let changed = tracker.update(vec![doc("Boleto.pdf"), doc("Edital.pdf")]);

        assert!(changed);
    }

    #[test]
    fn inbox_change_is_not_reported_when_listing_is_the_same() {
        // Events that change nothing the UI shows: a file that is not a
        // document, a partial download growing.
        let mut tracker = ListingTracker::new(vec![doc("Edital.pdf")]);

        let changed = tracker.update(vec![doc("Edital.pdf")]);

        assert!(!changed);
    }
}
