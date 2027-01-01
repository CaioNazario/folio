//! Folders that change, or cannot be read, while the full scan walks the
//! workspace (spec 05).

use std::fs;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};

use crate::documents::test_docs::write_doc;
use crate::indexing::reconcile::after_listing;
use crate::indexing::sweep::before_writes;
use crate::indexing::{ReconcileSummary, ScanOptions};
use crate::paths::RelativePath;
use crate::workspace::test_env::{FINISHES_WITHIN, TestEnv, on_another_thread};
use crate::workspace::{Workspace, icons};

const OPENING: ScanOptions = ScanOptions {
    remove_temp_files: true,
};
const LATER: ScanOptions = ScanOptions {
    remove_temp_files: false,
};

fn rel(text: &str) -> RelativePath {
    RelativePath::from_bytes(text).unwrap()
}

fn indexed(workspace: &Workspace, paths: &[&str]) {
    for path in paths {
        let path = write_doc(workspace, path, b"# nota");
        workspace.index_file(&path).unwrap();
    }
}

fn all_paths(workspace: &Workspace) -> Vec<String> {
    let docs = workspace.documents_inside(None).unwrap();
    docs.into_iter().map(|doc| doc.path.display()).collect()
}

/// Scans, running `change` once the root and `folders` folders are done.
fn scan_changing(workspace: &Workspace, folders: u64, change: impl Fn()) -> ReconcileSummary {
    let mut progress = |progress: crate::indexing::ScanProgress| {
        if progress.dirs == folders + 1 {
            change();
        }
    };
    workspace.full_scan(LATER, &mut progress).unwrap()
}

#[test]
fn a_folder_renamed_after_its_visit_keeps_its_documents() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    // Folders are walked from the last to the first: `Zeta` before `Aulas`.
    indexed(&workspace, &["Aulas/Um.md", "Zeta/Dois.md"]);

    let summary = scan_changing(&workspace, 2, || {
        workspace.rename_dir(&rel("Zeta"), "Nova").unwrap();
    });

    assert_eq!(summary.missing, 0);
    assert_eq!(all_paths(&workspace), ["Aulas/Um.md", "Nova/Dois.md"]);
}

#[test]
fn a_folder_created_during_the_scan_keeps_its_documents() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, &["Curso/Um.md"]);

    let summary = scan_changing(&workspace, 1, || {
        indexed(&workspace, &["Nova/Dois.md"]);
    });

    assert_eq!(summary.missing, 0);
    assert_eq!(all_paths(&workspace), ["Curso/Um.md", "Nova/Dois.md"]);
}

#[test]
fn a_folder_that_leaves_during_the_scan_does_not_stop_it() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, &["Curso/Um.md"]);
    // Walked after `Curso`: proof that the scan went on.
    write_doc(&workspace, "Antes/Dois.md", b"# nota");
    let folder = workspace.root().join("Curso");
    after_listing::set(move |dir| {
        if dir == Some(&rel("Curso")) {
            fs::remove_dir_all(&folder).unwrap();
        }
    });

    let scanned = workspace.full_scan(LATER, &mut |_| {});

    let expected = ReconcileSummary {
        added: 1,
        missing: 1,
        ..Default::default()
    };
    assert_eq!(scanned.map_err(|e| e.to_string()), Ok(expected));
    assert_eq!(all_paths(&workspace), ["Antes/Dois.md"]);
}

/// Takes every permission from a folder and gives it back on drop, so the
/// temporary directory can be removed even when the test fails.
#[cfg(unix)]
struct Locked(std::path::PathBuf);

#[cfg(unix)]
impl Locked {
    fn new(folder: std::path::PathBuf) -> Self {
        set_mode(&folder, 0o000);
        Self(folder)
    }
}

#[cfg(unix)]
impl Drop for Locked {
    fn drop(&mut self) {
        set_mode(&self.0, 0o755);
    }
}

#[cfg(unix)]
fn set_mode(folder: &std::path::Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
}

/// `Trancada` with documents, a favorite and an icon below it; `Sumiu.md`
/// removed; and, walked after `Trancada`, a copy of one of its documents.
#[cfg(unix)]
fn with_folder_to_lock(workspace: &Workspace) {
    indexed(workspace, &["Sumiu.md", "Trancada/Funda/Dois.md"]);
    let one = write_doc(workspace, "Trancada/Um.md", b"# um");
    workspace.index_file(&one).unwrap();
    workspace.hash_stale_documents().unwrap();
    let deep = rel("Trancada/Funda");
    workspace.add_favorite_dir(&deep).unwrap();
    workspace.set_icon(&deep, Some("book")).unwrap();
    fs::remove_file(workspace.root().join("Sumiu.md")).unwrap();
    write_doc(workspace, "Outra/Copia.md", b"# um");
}

/// The favorites and the icon of the folder below the locked one.
#[cfg(unix)]
fn marks_of_the_deep_folder(workspace: &Workspace) -> (Vec<String>, Option<String>) {
    let favorites = workspace.favorites().unwrap();
    let names = favorites.into_iter().map(|f| f.name).collect();
    let icon = icons::icon_of(&workspace.conn(), &rel("Trancada/Funda")).unwrap();
    (names, icon)
}

#[cfg(unix)]
#[test]
fn an_unreadable_folder_is_skipped_and_its_documents_are_kept() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    with_folder_to_lock(&workspace);
    let _locked = Locked::new(workspace.root().join("Trancada"));
    if fs::read_dir(workspace.root().join("Trancada")).is_ok() {
        eprintln!("skipped: permissions do not hold for this user (root)");
        return;
    }

    let scanned = workspace.full_scan(OPENING, &mut |_| {});

    let expected = ReconcileSummary {
        added: 1,
        missing: 1,
        ..Default::default()
    };
    assert_eq!(scanned.map_err(|e| e.to_string()), Ok(expected));
    let kept = ["Outra/Copia.md", "Trancada/Funda/Dois.md", "Trancada/Um.md"];
    assert_eq!(all_paths(&workspace), kept);
    let marks = (vec!["Funda".to_string()], Some("book".to_string()));
    assert_eq!(marks_of_the_deep_folder(&workspace), marks);
}

/// What the index keeps about the workspace: documents, favorites and the icon
/// of `Curso`.
type Kept = (Vec<String>, Vec<String>, Option<String>);

fn kept(workspace: &Workspace) -> Kept {
    let favorites = workspace.favorites().unwrap();
    let favorites = favorites.into_iter().map(|f| f.name).collect();
    let icon = icons::icon_of(&workspace.conn(), &rel("Curso")).unwrap();
    (all_paths(workspace), favorites, icon)
}

fn with_marked_folder(workspace: &Workspace) {
    indexed(workspace, &["Solto.md", "Curso/Um.md"]);
    workspace.add_favorite_dir(&rel("Curso")).unwrap();
    workspace.set_icon(&rel("Curso"), Some("book")).unwrap();
}

/// Moves the root of the workspace away, as a rename outside Folio does.
fn taking_the_root_away(workspace: &Workspace) -> Box<dyn Fn()> {
    let root = workspace.root().to_path_buf();
    Box::new(move || fs::rename(&root, root.with_extension("fora")).unwrap())
}

/// The root leaves once it is scanned (`None`), or once `Curso` is listed:
/// whether the scan and a later reconciliation failed, and what was kept.
fn losing_the_root(
    leaving: fn(&Workspace) -> Box<dyn Fn()>,
    after_listing_of: Option<&str>,
) -> (bool, bool, Kept) {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    with_marked_folder(&workspace);
    let leave = leaving(&workspace);
    let scanned = match after_listing_of.map(rel) {
        None => workspace.full_scan(LATER, &mut |p| (p.dirs == 1).then(&leave).unwrap_or(())),
        Some(folder) => {
            after_listing::set(move |dir| (dir == Some(&folder)).then(&leave).unwrap_or(()));
            workspace.full_scan(LATER, &mut |_| {})
        }
    };
    after_listing::set(|_| {});
    let reconciled = workspace.reconcile_dir(Some(&rel("Curso")));
    (scanned.is_err(), reconciled.is_err(), kept(&workspace))
}

#[test]
fn a_workspace_that_leaves_during_the_scan_loses_nothing() {
    let before: Kept = (
        vec!["Curso/Um.md".into(), "Solto.md".into()],
        vec!["Curso".into()],
        Some("book".into()),
    );

    let gone = taking_the_root_away;
    assert_eq!(losing_the_root(gone, None), (true, true, before.clone()));
    assert_eq!(losing_the_root(gone, Some("Curso")), (true, true, before));
}

/// A new file the user cannot read, with the size of a document that is gone,
/// so reconnection asks for its content.
#[cfg(unix)]
fn with_file_to_lock(workspace: &Workspace) -> Locked {
    let old = write_doc(workspace, "Velha.md", b"# um");
    workspace.index_file(&old).unwrap();
    workspace.hash_stale_documents().unwrap();
    // Created before the removal: ext4 would reuse the freed inode, and with the
    // same size and date the new file would pass for a rename.
    write_doc(workspace, "Trancado.md", b"# um");
    fs::remove_file(workspace.root().join("Velha.md")).unwrap();
    write_doc(workspace, "Livre.md", b"# livre");
    write_doc(workspace, "Sub/Dois.md", b"# dois");
    Locked::new(workspace.root().join("Trancado.md"))
}

#[cfg(unix)]
#[test]
fn an_unreadable_file_does_not_skip_its_folder() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let _locked = with_file_to_lock(&workspace);
    if fs::read(workspace.root().join("Trancado.md")).is_ok() {
        eprintln!("skipped: permissions do not hold for this user (root)");
        return;
    }

    let scanned = workspace.full_scan(LATER, &mut |_| {});

    let expected = ReconcileSummary {
        added: 3,
        missing: 1,
        ..Default::default()
    };
    assert_eq!(scanned.map_err(|e| e.to_string()), Ok(expected));
    let present = ["Livre.md", "Sub/Dois.md", "Trancado.md"];
    assert_eq!(all_paths(&workspace), present);
}

/// Keeps a folder listable but refuses changes in it, until drop.
#[cfg(unix)]
struct ReadOnly(std::path::PathBuf);

#[cfg(unix)]
impl Drop for ReadOnly {
    fn drop(&mut self) {
        set_mode(&self.0, 0o755);
    }
}

#[cfg(unix)]
#[test]
fn a_leftover_that_cannot_be_removed_does_not_skip_its_folder() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    write_doc(&workspace, "Curso/.folio-tmp-a1b2c3", b"sobra");
    write_doc(&workspace, "Curso/Um.md", b"# nota");
    let folder = ReadOnly(workspace.root().join("Curso"));
    set_mode(&folder.0, 0o555);
    if fs::write(folder.0.join("prova"), b"").is_ok() {
        eprintln!("skipped: permissions do not hold for this user (root)");
        return;
    }

    let scanned = workspace.full_scan(OPENING, &mut |_| {});

    let expected = ReconcileSummary {
        added: 1,
        ..Default::default()
    };
    assert_eq!(scanned.map_err(|e| e.to_string()), Ok(expected));
    assert_eq!(all_paths(&workspace), ["Curso/Um.md"]);
}

#[test]
fn a_folder_that_leaves_after_its_visit_has_its_documents_missing() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, &["Solto.md", "Curso/Um.md"]);
    let folder = workspace.root().join("Curso");

    // Reported between the visit of `Curso` and the listing of its folders.
    let summary = scan_changing(&workspace, 1, || {
        fs::remove_dir_all(&folder).unwrap();
    });

    assert_eq!(summary.missing, 1);
    assert_eq!(all_paths(&workspace), ["Solto.md"]);
}

/// `Curso` and `Aulas`, walked in this order, become files right after `Curso`
/// is listed.
fn replace_with_files_during_the_scan(workspace: &Workspace) {
    let root = workspace.root().to_path_buf();
    after_listing::set(move |dir| {
        if dir != Some(&rel("Curso")) {
            return;
        }
        for name in ["Curso", "Aulas"] {
            fs::remove_dir_all(root.join(name)).unwrap();
            fs::write(root.join(name), b"arquivo").unwrap();
        }
    });
}

#[test]
fn a_folder_replaced_by_a_file_does_not_stop_the_scan() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, &["Curso/Um.md", "Aulas/Dois.md"]);
    // Walked after both: proof that the scan went on.
    write_doc(&workspace, "Antes/Tres.md", b"# tres");
    replace_with_files_during_the_scan(&workspace);

    let scanned = workspace.full_scan(LATER, &mut |_| {});

    let expected = ReconcileSummary {
        added: 1,
        missing: 2,
        ..Default::default()
    };
    assert_eq!(scanned.map_err(|e| e.to_string()), Ok(expected));
    assert_eq!(all_paths(&workspace), ["Antes/Tres.md"]);
}

/// Scans on another thread, stopping before each write of the end of the scan
/// until told to go on.
fn scan_pausing_at_the_end(workspace: &Arc<Workspace>) -> (Receiver<()>, Sender<()>) {
    let ((paused, pauses), (go, told)) = (channel(), channel());
    on_another_thread(workspace, move |workspace| {
        before_writes::set(move || {
            paused.send(()).unwrap();
            // Longer than a list is waited for, so a blocked one is what fails.
            told.recv_timeout(FINISHES_WITHIN * 3).unwrap();
        });
        workspace.full_scan(LATER, &mut |_| {}).unwrap();
    });
    (pauses, go)
}

#[test]
fn a_list_does_not_wait_for_the_end_of_the_scan() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    indexed(&workspace, &["Nota.md"]);
    let (pauses, go) = scan_pausing_at_the_end(&workspace);

    // The missing documents, then the icons and the favorites.
    let listed: Vec<Result<usize, RecvTimeoutError>> = (0..3)
        .map(|_| {
            pauses.recv_timeout(FINISHES_WITHIN).unwrap();
            let list = on_another_thread(&workspace, |workspace| {
                workspace.list_documents(None).unwrap().len()
            });
            let listed = list.recv_timeout(FINISHES_WITHIN);
            go.send(()).unwrap();
            listed
        })
        .collect();

    assert_eq!(listed, [Ok(1), Ok(1), Ok(1)]);
}

/// Leaves an empty directory where the root was, as an unmounted disk does.
fn unmounting(workspace: &Workspace) -> Box<dyn Fn()> {
    let root = workspace.root().to_path_buf();
    let take = taking_the_root_away(workspace);
    Box::new(move || {
        take();
        fs::create_dir(&root).unwrap();
    })
}

#[test]
fn an_unmounted_workspace_that_leaves_an_empty_root_loses_nothing() {
    let before: Kept = (
        vec!["Curso/Um.md".into(), "Solto.md".into()],
        vec!["Curso".into()],
        Some("book".into()),
    );

    let gone = unmounting;
    assert_eq!(losing_the_root(gone, None), (true, true, before.clone()));
    assert_eq!(losing_the_root(gone, Some("Curso")), (true, true, before));
}

#[cfg(unix)]
#[test]
fn a_folder_that_stops_being_readable_has_its_subfolders_kept() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    indexed(&workspace, &["Antes/Dois.md", "Curso/Sub/Um.md"]);
    let folder = ReadOnly(workspace.root().join("Curso"));
    set_mode(&folder.0, 0o000);
    if fs::read_dir(&folder.0).is_ok() {
        eprintln!("skipped: permissions do not hold for this user (root)");
        return;
    }
    set_mode(&folder.0, 0o755);

    // Reported between the visit of `Curso` and the listing of its folders.
    let summary = scan_changing(&workspace, 1, || set_mode(&folder.0, 0o000));

    assert_eq!(summary.missing, 0);
    let kept = ["Antes/Dois.md", "Curso/Sub/Um.md"];
    assert_eq!(all_paths(&workspace), kept);
}
