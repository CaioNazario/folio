//! The inbox watcher against a real folder (spec 09, "Atualização ao vivo").

use std::fs;
use std::sync::mpsc;
use std::time::Duration;

use folio_core::inbox::{list_inbox, watch_inbox};

/// Well above the 500 ms debounce, for a loaded CI machine.
const WAIT: Duration = Duration::from_secs(10);

#[test]
fn watch_inbox_reports_a_file_renamed_into_the_folder() {
    let inbox = tempfile::tempdir().unwrap();
    let (sender, received) = mpsc::channel();
    let initial = list_inbox(inbox.path()).unwrap();
    let _watcher = watch_inbox(inbox.path(), initial, move |listing| {
        let names: Vec<String> = listing.into_iter().map(|doc| doc.name).collect();
        let _ = sender.send(names);
    })
    .unwrap();

    // As a browser does: download into a partial file, then rename it.
    let partial = inbox.path().join("Edital.pdf.part");
    fs::write(&partial, "%PDF-1.7\n").unwrap();
    fs::rename(&partial, inbox.path().join("Edital.pdf")).unwrap();

    let names = received.recv_timeout(WAIT).unwrap();
    assert_eq!(names, ["Edital.pdf"]);
}
