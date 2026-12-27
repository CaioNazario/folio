use std::fs;
use std::sync::Arc;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread;
use std::time::Instant;

use uuid::Uuid;

use crate::documents::ops::before_disk;
use crate::documents::test_docs::write_doc;
use crate::indexing::reconcile::after_listing;
use crate::indexing::{ReconcileSummary, ScanOptions};
use crate::library::LibraryQuery;
use crate::paths::RelativePath;
use crate::recents::ReadingPosition;
use crate::search::SearchQuery;
use crate::workspace::test_env::{FINISHES_WITHIN, STILL_WAITING, TestEnv, on_another_thread};
use crate::workspace::{Workspace, icons};

fn rel(path: &str) -> RelativePath {
    RelativePath::from_bytes(path).unwrap()
}

fn indexed(workspace: &Workspace, path: &str) {
    let path = write_doc(workspace, path, b"# nota");
    workspace.index_file(&path).unwrap();
}

fn paths(workspace: &Workspace) -> Vec<RelativePath> {
    let documents = workspace.documents_inside(None).unwrap();
    documents.into_iter().map(|doc| doc.path).collect()
}

#[test]
fn a_write_from_another_thread_waits_for_the_open_batch() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let batch = workspace.begin_batch().unwrap();

    let write = on_another_thread(&workspace, |workspace| {
        workspace.set_icon(&rel("Curso"), Some("book")).unwrap();
    });
    let during = write.recv_timeout(STILL_WAITING);
    batch.commit().unwrap();
    let after = write.recv_timeout(FINISHES_WITHIN);

    assert_eq!((during, after), (Err(RecvTimeoutError::Timeout), Ok(())));
}

#[test]
fn a_folder_renamed_during_a_batch_is_moved_in_the_index() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    indexed(&workspace, "Faculdade/Nota.md");
    let batch = workspace.begin_batch().unwrap();

    let rename = on_another_thread(&workspace, |workspace| {
        workspace.rename_dir(&rel("Faculdade"), "Curso").unwrap()
    });
    let during = rename.recv_timeout(STILL_WAITING);
    batch.commit().unwrap();
    let after = rename.recv_timeout(FINISHES_WITHIN);

    assert_eq!(during, Err(RecvTimeoutError::Timeout));
    assert_eq!(after, Ok(rel("Curso")));
    assert_eq!(paths(&workspace), [rel("Curso/Nota.md")]);
}

#[test]
fn a_rolled_back_batch_keeps_what_other_threads_wrote() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let batch = workspace.begin_batch().unwrap();
    indexed(&workspace, "Lote.md");

    let import = on_another_thread(&workspace, |workspace| indexed(workspace, "Importado.md"));
    let during = import.recv_timeout(STILL_WAITING);
    drop(batch);
    let after = import.recv_timeout(FINISHES_WITHIN);

    assert_eq!((during, after), (Err(RecvTimeoutError::Timeout), Ok(())));
    assert_eq!(paths(&workspace), [rel("Importado.md")]);
}

/// The tree, as the sidebar lists it: names at the root, the documents of the
/// first folder and of the workspace.
fn tree(workspace: &Workspace) -> (Vec<String>, Vec<u64>) {
    let root = workspace.dir_contents(None).unwrap();
    let names = root.documents.iter().map(|doc| doc.name.clone());
    let totals = workspace.workspace_totals().unwrap();
    let counts = vec![root.folders[0].document_count, totals.documents];
    (names.collect(), counts)
}

/// How much each of the other lists of the screens has.
fn lists(workspace: &Workspace) -> Vec<usize> {
    let library = workspace.query_library(&LibraryQuery::default()).unwrap();
    let notes = SearchQuery {
        text: "md".into(),
        ..SearchQuery::default()
    };
    let folders = workspace.list_dirs(None).unwrap();
    vec![
        library.documents.len(),
        workspace.search(&notes).unwrap().len(),
        workspace.recent_documents(10).unwrap().len(),
        workspace.favorites().unwrap().len(),
        usize::from(folders[0].icon.is_some()),
        usize::from(workspace.last_destination().unwrap().is_some()),
        workspace.list_trash().unwrap().len(),
    ]
}

#[test]
fn a_read_during_a_batch_does_not_wait() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    indexed(&workspace, "Solta.md");
    indexed(&workspace, "Curso/Aula.md");
    workspace.set_icon(&rel("Curso"), Some("book")).unwrap();
    let batch = workspace.begin_batch().unwrap();
    indexed(&workspace, "Nova.md");

    let read = on_another_thread(&workspace, |workspace| (tree(workspace), lists(workspace)));
    let during = read.recv_timeout(FINISHES_WITHIN);
    let write = on_another_thread(&workspace, |workspace| {
        workspace.set_icon(&rel("Curso"), None).unwrap();
    });
    let written = write.recv_timeout(STILL_WAITING);
    batch.commit().unwrap();

    let names = vec!["Nova.md".to_string(), "Solta.md".to_string()];
    assert_eq!(during, Ok(((names, vec![1, 3]), vec![3, 3, 0, 0, 1, 0, 0])));
    assert_eq!(written, Err(RecvTimeoutError::Timeout));
}

/// A favorite and recently opened document in `Faculdade`.
fn loved_note(workspace: &Workspace) -> Uuid {
    indexed(workspace, "Faculdade/Nota.md");
    let id = workspace.documents_inside(None).unwrap()[0].id;
    workspace.toggle_favorite_document(id).unwrap();
    workspace.record_opened(id).unwrap();
    id
}

/// The id and path of every document, and how many favorites and recents.
fn kept(workspace: &Workspace) -> (Vec<(Uuid, RelativePath)>, usize, usize) {
    let documents = workspace.documents_inside(None).unwrap();
    let documents = documents.into_iter().map(|doc| (doc.id, doc.path));
    let favorites = workspace.favorites().unwrap().len();
    let recents = workspace.recent_documents(10).unwrap().len();
    (documents.collect(), favorites, recents)
}

#[test]
fn a_folder_rename_waits_for_the_batch_before_touching_the_disk() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let id = loved_note(&workspace);
    let on_disk = |name: &str| workspace.root().join(name).exists();
    let batch = workspace.begin_batch().unwrap();

    let rename = on_another_thread(&workspace, |workspace| {
        workspace.rename_dir(&rel("Faculdade"), "Curso").unwrap()
    });
    let during = rename.recv_timeout(STILL_WAITING);
    let old_still_there = (on_disk("Faculdade"), on_disk("Curso"));
    batch.commit().unwrap();
    let after = rename.recv_timeout(FINISHES_WITHIN);

    assert_eq!(old_still_there, (true, false));
    assert_eq!(
        (during, after),
        (Err(RecvTimeoutError::Timeout), Ok(rel("Curso")))
    );
    assert_eq!((on_disk("Faculdade"), on_disk("Curso")), (false, true));
    assert_eq!(kept(&workspace), (vec![(id, rel("Curso/Nota.md"))], 1, 1));
}

/// A note converted to the table `Notas.csv`, both read before.
fn converted_note(workspace: &Workspace) -> (Uuid, Uuid) {
    indexed(workspace, "Nota.md");
    indexed(workspace, "Notas.csv");
    let documents = workspace.documents_inside(None).unwrap();
    let (note, table) = (&documents[0], &documents[1]);
    workspace.record_conversion(note, table);
    let stopped = ReadingPosition::Scroll { fraction: 0.5 };
    workspace.record_opened(note.id).unwrap();
    workspace.save_position(note.id, stopped).unwrap();
    (note.id, table.id)
}

/// What the screen shows of an open note and of an open table.
fn shown(workspace: &Workspace, note: Uuid, table: Uuid) -> (Vec<bool>, Vec<usize>) {
    let view = workspace.document_view(note).unwrap();
    workspace.markdown_content(note).unwrap();
    workspace.document_bytes(note, None).unwrap();
    workspace.open_table(table).unwrap();
    workspace.resolve_link(note, "Notas.csv").unwrap();
    let found = vec![
        view.position.is_some(),
        workspace.position(note).unwrap().is_some(),
        workspace.converted_from(table).unwrap().is_some(),
        workspace.sheet_header_choice(table, 1).unwrap().is_some(),
    ];
    let derived = workspace.derivatives(note).unwrap().len();
    (found, vec![derived])
}

#[test]
fn an_open_batch_does_not_hold_what_a_document_shows() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let (note, table) = converted_note(&workspace);
    let batch = workspace.begin_batch().unwrap();

    let read = on_another_thread(&workspace, move |workspace| shown(workspace, note, table));
    let during = read.recv_timeout(FINISHES_WITHIN);
    batch.commit().unwrap();

    assert_eq!(during, Ok((vec![true, true, true, false], vec![1])));
}

/// Returns once `ready`, failing by time instead of hanging the suite.
fn wait_until(ready: impl Fn() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(start.elapsed() < FINISHES_WITHIN, "still waiting");
        thread::yield_now();
    }
}

#[test]
fn a_waiting_write_goes_before_the_next_batch() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let first = workspace.begin_batch().unwrap();
    let write = on_another_thread(&workspace, |workspace| {
        workspace.set_icon(&rel("Curso"), Some("book")).unwrap();
    });
    wait_until(|| workspace.conn.queued() == 1);

    first.commit().unwrap();
    let next = workspace.begin_batch().unwrap();
    let written = icons::icon_of(&workspace.conn(), &rel("Curso")).unwrap();
    next.commit().unwrap();

    assert_eq!(written, Some("book".to_string()));
    assert_eq!(write.recv_timeout(FINISHES_WITHIN), Ok(()));
}

#[test]
fn a_file_that_arrives_while_a_batch_waits_is_not_marked_missing() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let batch = workspace.begin_batch().unwrap();
    let scan = on_another_thread(&workspace, |workspace| {
        workspace.reconcile_dir(None).unwrap()
    });
    wait_until(|| workspace.conn.batches_queued() == 1);

    indexed(&workspace, "Importado.md");
    batch.commit().unwrap();
    let summary = scan.recv_timeout(FINISHES_WITHIN);

    assert_eq!(summary, Ok(ReconcileSummary::default()));
    assert_eq!(paths(&workspace), [rel("Importado.md")]);
}

/// `Curso/Entregue.md` and `Curso/Novo.md` leave right after `Curso` is
/// listed; the first one was already indexed.
fn leave_after_the_listing(workspace: &Workspace) {
    indexed(workspace, "Curso/Entregue.md");
    write_doc(workspace, "Curso/Novo.md", b"# nota");
    write_doc(workspace, "Curso/Fica.md", b"# nota");
    write_doc(workspace, "Depois/Outra.md", b"# nota");
    let root = workspace.root().to_path_buf();
    after_listing::set(move |dir| {
        if dir != Some(&rel("Curso")) {
            return;
        }
        for name in ["Curso/Entregue.md", "Curso/Novo.md"] {
            let _ = fs::remove_file(root.join(name));
        }
    });
}

#[test]
fn a_file_that_leaves_during_the_scan_does_not_stop_it() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    leave_after_the_listing(&workspace);
    let options = ScanOptions {
        remove_temp_files: false,
    };

    let scanned = workspace.full_scan(options, &mut |_| {});

    let expected = ReconcileSummary {
        added: 2,
        missing: 1,
        ..ReconcileSummary::default()
    };
    assert_eq!(scanned.map_err(|e| e.to_string()), Ok(expected));
    let present = [rel("Curso/Fica.md"), rel("Depois/Outra.md")];
    assert_eq!(paths(&workspace), present);
}

/// Runs `operation` on the only document and tries to open a batch right
/// before the file changes: what the try gave, and where the document ended.
fn batch_during(
    operation: fn(&Workspace, Uuid),
) -> (Result<(), RecvTimeoutError>, Vec<RelativePath>) {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    indexed(&workspace, "Faculdade/Nota.md");
    let id = workspace.documents_inside(None).unwrap()[0].id;
    let ((reached, at_disk), (go, told)) = (channel(), channel());
    let done = on_another_thread(&workspace, move |workspace| {
        before_disk::set(move || {
            reached.send(()).unwrap();
            told.recv_timeout(FINISHES_WITHIN).unwrap();
        });
        operation(workspace, id);
    });
    at_disk.recv_timeout(FINISHES_WITHIN).unwrap();
    let batch = on_another_thread(&workspace, |workspace| {
        workspace.begin_batch().unwrap().commit().unwrap();
    });
    let during = batch.recv_timeout(STILL_WAITING);
    go.send(()).unwrap();
    done.recv_timeout(FINISHES_WITHIN).unwrap();
    (during, paths(&workspace))
}

#[test]
fn no_batch_opens_while_a_document_is_renamed() {
    let renamed = batch_during(|workspace, id| {
        workspace.rename_document(id, "Aula").unwrap();
    });

    let expected = (
        Err(RecvTimeoutError::Timeout),
        vec![rel("Faculdade/Aula.md")],
    );
    assert_eq!(renamed, expected);
}

#[test]
fn no_batch_opens_while_a_document_is_moved() {
    let moved = batch_during(|workspace, id| {
        workspace.move_document(id, None).unwrap();
    });

    let expected = (Err(RecvTimeoutError::Timeout), vec![rel("Nota.md")]);
    assert_eq!(moved, expected);
}

/// Leaves the connection poisoned, as a panic of who holds it does.
fn panic_with_the_connection(workspace: &Arc<Workspace>) {
    let ended = on_another_thread(workspace, |workspace| {
        let _conn = workspace.conn();
        panic!("with the connection");
    });
    let ended: Result<(), _> = ended.recv_timeout(FINISHES_WITHIN);
    assert_eq!(ended, Err(RecvTimeoutError::Disconnected));
}

#[test]
fn waiting_still_works_after_a_panic_with_the_connection() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    panic_with_the_connection(&workspace);
    let batch = workspace.begin_batch().unwrap();
    let write = on_another_thread(&workspace, |workspace| {
        workspace.set_icon(&rel("Curso"), Some("book")).unwrap();
    });
    wait_until(|| workspace.conn.queued() == 1);

    workspace.conn.wake_waiting();
    let during = write.recv_timeout(STILL_WAITING);
    batch.commit().unwrap();
    let after = write.recv_timeout(FINISHES_WITHIN);

    assert_eq!(during, Err(RecvTimeoutError::Timeout));
    assert_eq!(after, Ok(()));
}
