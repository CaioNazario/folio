//! Entries of the workspace that cannot be read as the files they look like.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rustix::fs::{CWD, FileType, Mode, mknodat};

use crate::documents::test_docs::write_doc;
use crate::indexing::ScanOptions;
use crate::indexing::disk::broken_listing;
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::workspace::test_env::{FINISHES_WITHIN, TestEnv, on_another_thread};

const OPENING: ScanOptions = ScanOptions {
    remove_temp_files: true,
};
const LATER: ScanOptions = ScanOptions {
    remove_temp_files: false,
};

fn all_paths(workspace: &Workspace) -> Vec<String> {
    let docs = workspace.documents_inside(None).unwrap();
    docs.into_iter().map(|doc| doc.path.display()).collect()
}

/// The paths indexed by a scan that fails by time instead of hanging.
fn scanned_paths(workspace: &Arc<Workspace>) -> Result<Vec<String>, String> {
    let scan = on_another_thread(workspace, |workspace| {
        let scanned = workspace.full_scan(LATER, &mut |_| {});
        scanned
            .map(|_| all_paths(workspace))
            .map_err(|e| e.to_string())
    });
    scan.recv_timeout(FINISHES_WITHIN)
        .map_err(|e| e.to_string())?
}

fn make_pipe(path: &Path) {
    // No child process: it would hold on to the locks of the other tests.
    mknodat(CWD, path, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
}

#[test]
fn a_named_pipe_is_not_a_document() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    write_doc(&workspace, "Nota.md", b"# nota");
    let root = workspace.root();
    make_pipe(&root.join("Cano.md"));
    symlink(root.join("Cano.md"), root.join("Atalho.md")).unwrap();
    symlink(root.join("Nota.md"), root.join("Elo.md")).unwrap();

    let found = scanned_paths(&workspace);

    let expected = vec!["Elo.md".to_string(), "Nota.md".to_string()];
    assert_eq!(found, Ok(expected));
}

fn rel(text: &str) -> RelativePath {
    RelativePath::from_bytes(text).unwrap()
}

/// A folder under `a` so deep that, once `a` is renamed to `long`, its path is
/// past the limit of the system while the one of its parent is not: reading it
/// fails, as in a broken mount, without root.
fn deep_folder(workspace: &Workspace, long: &str) -> (String, String) {
    let renamed = workspace.root().join(long).as_os_str().len();
    let mut parent = "a".to_string();
    while renamed + parent.len() < 3850 {
        parent = format!("{parent}/{}", "d".repeat(90));
    }
    let child = format!("{parent}/{}", "f".repeat(250));
    (parent, child)
}

/// Scans a tree and renames `a`, so that its deepest folder stops being
/// readable, and removes `Sumiu.md` as a control. Returns the documents that
/// must be kept, at their new paths.
fn break_a_deep_folder(workspace: &Workspace) -> Vec<String> {
    let long = "x".repeat(250);
    let (parent, child) = deep_folder(workspace, &long);
    write_doc(workspace, &format!("{child}/Dentro.md"), b"# dentro");
    write_doc(workspace, &format!("{parent}/Perto.md"), b"# perto");
    write_doc(workspace, "Sumiu.md", b"# sumiu");
    workspace.full_scan(LATER, &mut |_| {}).unwrap();
    workspace.rename_dir(&rel("a"), &long).unwrap();
    fs::remove_file(workspace.root().join("Sumiu.md")).unwrap();
    let moved = |path: String| path.replacen('a', &long, 1);
    let unreadable = fs::read_dir(workspace.root().join(moved(child.clone())));
    assert_eq!(
        unreadable.map(drop).map_err(|e| e.kind()),
        Err(std::io::ErrorKind::InvalidFilename)
    );
    let mut kept = vec![
        moved(format!("{parent}/Perto.md")),
        moved(format!("{child}/Dentro.md")),
    ];
    kept.sort();
    kept
}

#[test]
fn a_folder_with_a_disk_error_is_skipped_and_its_documents_are_kept() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let kept = break_a_deep_folder(&workspace);

    let scanned = workspace.full_scan(OPENING, &mut |_| {});

    let found = scanned
        .map(|summary| (summary.missing, all_paths(&workspace)))
        .map_err(|e| e.to_string());
    assert_eq!(found, Ok((1, kept)));
}

#[test]
fn a_folder_whose_listing_breaks_halfway_is_skipped() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    for path in ["Quebrada/Um.md", "Quebrada/Sub/Dois.md", "Sumiu.md"] {
        write_doc(&workspace, path, b"# nota");
    }
    workspace.full_scan(LATER, &mut |_| {}).unwrap();
    fs::remove_file(workspace.root().join("Sumiu.md")).unwrap();
    broken_listing::set(workspace.root().join("Quebrada"));

    let scanned = workspace.full_scan(LATER, &mut |_| {});

    let found = scanned
        .map(|summary| (summary.missing, all_paths(&workspace)))
        .map_err(|e| e.to_string());
    let kept = ["Quebrada/Sub/Dois.md", "Quebrada/Um.md"];
    assert_eq!(found, Ok((1, kept.map(String::from).to_vec())));
}

/// Like [`break_a_deep_folder`], with a folder that can still be listed and one
/// file in it whose path is past the limit: only that file cannot be read.
fn break_a_deep_file(workspace: &Workspace) -> Vec<String> {
    let long = "x".repeat(250);
    let (parent, _) = deep_folder(workspace, &long);
    let file = format!("{parent}/{}.md", "f".repeat(247));
    write_doc(workspace, &file, b"# longe");
    write_doc(workspace, &format!("{parent}/Perto.md"), b"# perto");
    write_doc(workspace, "Sumiu.md", b"# sumiu");
    workspace.full_scan(LATER, &mut |_| {}).unwrap();
    workspace.rename_dir(&rel("a"), &long).unwrap();
    fs::remove_file(workspace.root().join("Sumiu.md")).unwrap();
    let moved = |path: String| path.replacen('a', &long, 1);
    let unreadable = fs::metadata(workspace.root().join(moved(file.clone())));
    assert_eq!(
        unreadable.map(drop).map_err(|e| e.kind()),
        Err(std::io::ErrorKind::InvalidFilename)
    );
    let mut kept = vec![moved(format!("{parent}/Perto.md")), moved(file)];
    kept.sort();
    kept
}

#[test]
fn a_file_with_a_disk_error_does_not_stop_the_scan() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let kept = break_a_deep_file(&workspace);

    let scanned = workspace.full_scan(LATER, &mut |_| {});

    let found = scanned
        .map(|summary| (summary.missing, all_paths(&workspace)))
        .map_err(|e| e.to_string());
    assert_eq!(found, Ok((1, kept)));
}

/// Gives a folder its permissions back on drop, so the temporary directory can
/// be removed even when the test fails.
struct Reopened(PathBuf);

impl Drop for Reopened {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

/// Lets `folder` be listed, but nothing in it be reached.
fn lock_the_door(folder: PathBuf) -> Reopened {
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o644)).unwrap();
    Reopened(folder)
}

#[test]
fn a_folder_that_lists_but_cannot_be_entered_keeps_its_shortcuts() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    write_doc(&workspace, "Nota.md", b"# nota");
    write_doc(&workspace, "Fechada/Um.md", b"# um");
    write_doc(&workspace, "Sumiu.md", b"# sumiu");
    let root = workspace.root();
    symlink(root.join("Nota.md"), root.join("Fechada/Elo.md")).unwrap();
    workspace.full_scan(LATER, &mut |_| {}).unwrap();
    fs::remove_file(root.join("Sumiu.md")).unwrap();
    let _reopened = lock_the_door(root.join("Fechada"));

    let scanned = workspace.full_scan(LATER, &mut |_| {});

    let found = scanned
        .map(|summary| (summary.missing, all_paths(&workspace)))
        .map_err(|e| e.to_string());
    let kept = ["Fechada/Elo.md", "Fechada/Um.md", "Nota.md"];
    assert_eq!(found, Ok((1, kept.map(String::from).to_vec())));
}
