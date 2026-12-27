use std::cell::Cell;
use std::fs;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};

use super::Passes;

use crate::documents::test_docs::write_doc;
use crate::library::LibraryQuery;
use crate::paths::RelativePath;
use crate::workspace::test_env::TestEnv;
use crate::workspace::{Workspace, WorkspaceSlot};

const NOTE: &[u8] = b"---\ntitle: Tese\n---\n";

/// Listens for the passes that become due, and runs the first one, asked by
/// the listening itself.
fn listening(workspace: &Workspace) -> Receiver<()> {
    let (start, due) = channel();
    workspace.on_metadata_due(move || {
        start.send(()).unwrap();
        Ok(())
    });
    run_due(workspace, &due);
    due
}

/// Runs the passes asked for so far, and tells how many were asked.
fn run_due(workspace: &Workspace, due: &Receiver<()>) -> usize {
    let asked = due.try_iter().count();
    for _ in 0..asked {
        workspace.run_metadata_passes(&|| ());
    }
    asked
}

/// Writes a document and finds it by reconciliation.
fn arrive(workspace: &Workspace, name: &str, content: &[u8]) {
    write_doc(workspace, name, content);
    workspace.reconcile_dir(None).unwrap();
}

fn titles(workspace: &Workspace) -> Vec<String> {
    let query = LibraryQuery::default();
    let documents = workspace.query_library(&query).unwrap().documents;
    documents
        .into_iter()
        .map(|document| document.title)
        .collect()
}

fn read(workspace: &Workspace) {
    workspace.read_missing_metadata(&|| false, &|| ()).unwrap();
}

#[test]
fn a_new_document_is_read_without_reopening_the_workspace() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let due = listening(&workspace);

    arrive(&workspace, "a.md", NOTE);
    let asked = run_due(&workspace, &due);

    assert_eq!((asked, titles(&workspace)), (1, vec!["Tese".to_string()]));
}

#[test]
fn an_edited_document_is_read_again() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let due = listening(&workspace);
    arrive(&workspace, "a.md", NOTE);
    run_due(&workspace, &due);

    arrive(&workspace, "a.md", b"---\ntitle: Outra tese\n---\n");
    let asked = run_due(&workspace, &due);

    let expected = (1, vec!["Outra tese".to_string()]);
    assert_eq!((asked, titles(&workspace)), expected);
}

#[test]
fn requests_during_a_pass_run_one_more_pass_at_the_end() {
    let passes = Passes::default();
    let (start, due) = channel();
    passes.listen(Arc::new(move || {
        start.send(()).unwrap();
        Ok(())
    }));
    let ran = Cell::new(0);

    passes.run(&|| {
        ran.set(ran.get() + 1);
        if ran.get() == 1 {
            passes.request();
            passes.request();
        }
    });
    let during = (due.try_iter().count(), ran.get());
    passes.request();

    // One start for the listening; after the end, a request starts again.
    assert_eq!((during, due.try_iter().count()), ((1, 2), 1));
}

#[test]
fn a_replaced_workspace_receives_no_pass() {
    let env = TestEnv::new();
    let slot = WorkspaceSlot::default();
    let replaced = slot
        .open(&env.dir("Folio"), &env.services)
        .unwrap()
        .workspace;
    let due = listening(&replaced);
    arrive(&replaced, "a.md", NOTE);

    slot.open(&env.dir("Outra"), &env.services).unwrap();
    let pending = run_due(&replaced, &due);
    // A thread of the replaced one, such as its scan, is still indexing.
    arrive(&replaced, "b.md", NOTE);
    let asked_after = run_due(&replaced, &due);

    // The pass asked before the switch reads nothing, and none is asked after.
    let unread = vec!["a".to_string(), "b".to_string()];
    assert_eq!(
        ((pending, asked_after), titles(&replaced)),
        ((1, 0), unread)
    );
}

#[test]
fn a_workspace_returned_to_receives_passes_again() {
    let env = TestEnv::new();
    let (first, second) = (env.dir("Folio"), env.dir("Outra"));
    let slot = WorkspaceSlot::default();
    let held = slot.open(&first, &env.services).unwrap().workspace;
    let due = listening(&held);

    slot.open(&second, &env.services).unwrap();
    arrive(&held, "a.md", NOTE);
    let while_away = run_due(&held, &due);
    slot.open(&first, &env.services).unwrap();
    // As the app does on a fresh opening: it listens again.
    let due_back = listening(&held);
    arrive(&held, "b.md", NOTE);
    let asked_back = run_due(&held, &due_back);

    let read = vec!["Tese".to_string(), "Tese".to_string()];
    assert_eq!(((while_away, asked_back), titles(&held)), ((0, 1), read));
}

#[test]
fn documents_of_a_batch_ask_for_one_pass_when_it_ends() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let due = listening(&workspace);

    let batch = workspace.begin_batch().unwrap();
    for name in ["a.md", "b.md"] {
        let path = write_doc(&workspace, name, NOTE);
        workspace.index_file(&path).unwrap();
    }
    let while_open = run_due(&workspace, &due);
    batch.commit().unwrap();
    let after_commit = run_due(&workspace, &due);
    workspace.begin_batch().unwrap().commit().unwrap();
    let after_empty = run_due(&workspace, &due);

    assert_eq!((while_open, after_commit, after_empty), (0, 1, 0));
}

#[test]
fn metadata_lost_to_a_rolled_back_batch_is_read_again() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let due = listening(&workspace);
    let path = write_doc(&workspace, "a.md", NOTE);
    workspace.index_file(&path).unwrap();
    // The pass of that document is already past its queue: nothing is left
    // pending that could read it again by itself.
    workspace.passes.run(&|| ());
    due.try_iter().count();

    let batch = workspace.begin_batch().unwrap();
    read(&workspace);
    let read_inside = titles(&workspace);
    drop(batch);
    let rolled_back = titles(&workspace);
    let asked = run_due(&workspace, &due);

    let (read, unread) = (vec!["Tese".to_string()], vec!["a".to_string()]);
    assert_eq!(
        (read_inside, rolled_back, asked, titles(&workspace)),
        (read.clone(), unread, 1, read)
    );
}

#[test]
fn a_panic_does_not_turn_the_passes_off() {
    let passes = Passes::default();
    let (start, due) = channel();
    passes.listen(Arc::new(move || {
        start.send(()).unwrap();
        Ok(())
    }));
    due.try_iter().count();

    let pass = || passes.run(&|| panic!("the pass broke"));
    let panicked = catch_unwind(AssertUnwindSafe(pass)).is_err();
    passes.request();

    assert_eq!((panicked, due.try_iter().count()), (true, 1));
}

#[test]
fn a_pass_that_cannot_start_is_given_back() {
    let passes = Passes::default();
    let tried = Arc::new(AtomicUsize::new(0));
    let calls = tried.clone();
    passes.listen(Arc::new(move || {
        match calls.fetch_add(1, Ordering::SeqCst) {
            0 => Err(io::Error::other("no thread")),
            _ => Ok(()),
        }
    }));

    passes.request();

    assert_eq!(tried.load(Ordering::SeqCst), 2);
}

#[test]
fn a_document_renamed_during_a_pass_is_read() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let due = listening(&workspace);
    arrive(&workspace, "a.md", NOTE);
    let id = workspace.list_documents(None).unwrap()[0].id;
    let (path, away) = (workspace.root().join("a.md"), env.home().join("a.md"));

    // The whole pass ends before the index learns of the new path.
    fs::rename(&path, &away).unwrap();
    run_due(&workspace, &due);
    fs::rename(&away, &path).unwrap();
    workspace.rename_document(id, "b").unwrap();
    let asked = run_due(&workspace, &due);

    assert_eq!((asked, titles(&workspace)), (1, vec!["Tese".to_string()]));
}

#[test]
fn a_file_changed_since_the_index_waits_to_be_indexed_again() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let due = listening(&workspace);
    arrive(&workspace, "a.md", NOTE);
    write_doc(&workspace, "a.md", b"---\ntitle: Outra tese\n---\n");

    let reports = Cell::new(0);
    due.try_iter().count();
    workspace.run_metadata_passes(&|| reports.set(reports.get() + 1));
    let sql = "SELECT count(*) FROM document_metadata";
    let rows: i64 = workspace
        .conn()
        .query_row(sql, [], |row| row.get(0))
        .unwrap();
    workspace.reconcile_dir(None).unwrap();
    run_due(&workspace, &due);

    let read = vec!["Outra tese".to_string()];
    assert_eq!((reports.get(), rows, titles(&workspace)), (0, 0, read));
}

/// How many times a start that fails once is tried.
fn tries_of_a_failing_start(asked_meanwhile: bool) -> usize {
    let passes = Arc::new(Passes::default());
    let tried = Arc::new(AtomicUsize::new(0));
    let (asking, calls) = (passes.clone(), tried.clone());
    passes.listen(Arc::new(move || {
        if calls.fetch_add(1, Ordering::SeqCst) > 0 {
            return Ok(());
        }
        if asked_meanwhile {
            asking.request();
        }
        Err(io::Error::other("no thread"))
    }));
    tried.load(Ordering::SeqCst)
}

#[test]
fn what_was_asked_while_a_start_failed_is_not_lost() {
    let with_and_without = (
        tries_of_a_failing_start(true),
        tries_of_a_failing_start(false),
    );

    assert_eq!(with_and_without, (2, 1));
}

/// How many passes are started after one that panicked.
fn starts_after_a_panicked_pass(asked_meanwhile: bool) -> usize {
    let passes = Passes::default();
    let (start, due) = channel();
    passes.listen(Arc::new(move || {
        start.send(()).unwrap();
        Ok(())
    }));
    due.try_iter().count();

    let pass = || {
        passes.run(&|| {
            if asked_meanwhile {
                passes.request();
            }
            panic!("the pass broke");
        })
    };
    catch_unwind(AssertUnwindSafe(pass)).unwrap_err();
    due.try_iter().count()
}

#[test]
fn what_was_asked_during_a_pass_that_panicked_is_not_lost() {
    let with_and_without = (
        starts_after_a_panicked_pass(true),
        starts_after_a_panicked_pass(false),
    );

    assert_eq!(with_and_without, (1, 0));
}

#[test]
fn a_due_pass_waits_for_the_open_batch() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let due = listening(&workspace);
    let path = write_doc(&workspace, "a.md", NOTE);
    workspace.index_file(&path).unwrap();

    let batch = workspace.begin_batch().unwrap();
    run_due(&workspace, &due);
    let inside = titles(&workspace);
    batch.commit().unwrap();
    let asked = run_due(&workspace, &due);

    let (unread, read) = (vec!["a".to_string()], vec!["Tese".to_string()]);
    assert_eq!((inside, asked, titles(&workspace)), (unread, 1, read));
}

#[test]
fn a_restored_folder_asks_for_the_metadata_it_lacks() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    write_doc(&workspace, "Aula/a.md", NOTE);
    let folder = RelativePath::from_bytes("Aula").unwrap();
    workspace.reconcile_dir(Some(&folder)).unwrap();
    // Deleted before any pass could read what is in it.
    workspace.delete_dir(&folder).unwrap();
    let due = listening(&workspace);

    let item = workspace.list_trash().unwrap()[0].id.parse().unwrap();
    workspace.restore_from_trash(item, None).unwrap();
    let asked = run_due(&workspace, &due);

    assert_eq!((asked, titles(&workspace)), (1, vec!["Tese".to_string()]));
}
