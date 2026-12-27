use std::cell::RefCell;
use std::io::ErrorKind;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};

use rusqlite::OptionalExtension;
use uuid::Uuid;

use crate::clock::Clock;
use crate::documents::test_docs::write_doc;
use crate::library::LibraryQuery;
use crate::workspace::Workspace;
use crate::workspace::test_env::{FINISHES_WITHIN, STILL_WAITING, TestEnv, on_another_thread};
use crate::{Error, Result};

const NOTE: &[u8] = b"---\ntitle: Tese\n---\n";

fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, path, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

/// Runs `sql` on the row of the document `id` alone.
fn update(workspace: &Workspace, sql: &str, column: &str, id: Uuid) {
    let sql = format!("{sql} WHERE {column} = ?1");
    workspace.conn().execute(&sql, [id.to_string()]).unwrap();
}

fn cached_title(workspace: &Workspace, id: Uuid) -> Option<String> {
    let sql = "SELECT title FROM document_metadata WHERE document_id = ?1";
    let row = workspace
        .conn()
        .query_row(sql, [id.to_string()], |row| row.get(0));
    row.optional().unwrap().flatten()
}

/// Passes the signature check, so it stays valid, but cannot be read.
const CORRUPT: &[u8] = b"%PDF-1.7\nnothing else";

fn read_all(workspace: &Workspace) {
    workspace.read_missing_metadata(&|| false, &|| ()).unwrap();
}

fn cache(workspace: &Workspace, ids: [Uuid; 3]) {
    for id in ids {
        workspace.document_metadata(id).unwrap();
    }
}

/// Ages the cached row of `older` to the first extraction and changes the
/// file of `stale`.
fn outdate(workspace: &Workspace, older: Uuid, stale: Uuid) {
    let sql = r#"UPDATE document_metadata SET extra = '{"folio:extraction":1}'"#;
    update(workspace, sql, "document_id", older);
    let sql = "UPDATE documents SET size = size + 1";
    update(workspace, sql, "id", stale);
}

/// Documents without metadata that the queue has no business reading.
fn index_left_out(workspace: &Workspace) {
    indexed(workspace, "notas.txt", b"a");
    for (name, sql) in [
        ("invalido.md", "UPDATE documents SET valid = 0"),
        ("protegido.md", "UPDATE documents SET protected = 1"),
        ("sumido.md", "UPDATE documents SET missing_since = 1"),
    ] {
        let id = indexed(workspace, name, NOTE);
        update(workspace, sql, "id", id);
    }
}

#[test]
fn only_documents_without_fresh_metadata_enter_the_queue() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let older = indexed(&workspace, "antigo.md", NOTE);
    let fresh = indexed(&workspace, "em dia.md", NOTE);
    let new = indexed(&workspace, "novo.md", NOTE);
    let stale = indexed(&workspace, "tamanho.md", NOTE);
    cache(&workspace, [older, fresh, stale]);
    outdate(&workspace, older, stale);
    index_left_out(&workspace);

    let queue = workspace.metadata_queue().unwrap();

    assert_eq!(queue, [older, new, stale]);
}

#[test]
fn a_corrupt_file_does_not_stop_the_queue() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let corrupt = indexed(&workspace, "a.pdf", CORRUPT);
    let note = indexed(&workspace, "b.md", NOTE);

    read_all(&workspace);

    let titles = [corrupt, note].map(|id| cached_title(&workspace, id));
    assert_eq!(titles, [None, Some("Tese".to_string())]);
    assert!(matches!(
        workspace.document_metadata(corrupt),
        Err(Error::ReadFailed(_))
    ));
}

#[test]
fn a_reader_panic_does_not_stop_the_queue() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let broken = indexed(&workspace, "a.md", NOTE);
    let note = indexed(&workspace, "b.md", NOTE);
    let read = |id| {
        assert!(id != broken, "the reader broke");
        workspace.document_metadata(id).map(drop)
    };

    workspace.read_queue(&read, &|| false, &|| ()).unwrap();

    let titles = [broken, note].map(|id| cached_title(&workspace, id));
    assert_eq!(titles, [None, Some("Tese".to_string())]);
}

/// Runs the queue and tells which documents it tried to read.
fn tried(workspace: &Workspace) -> Vec<Uuid> {
    let tried = RefCell::new(Vec::new());
    let read = |id| {
        tried.borrow_mut().push(id);
        workspace.document_metadata(id).map(drop)
    };
    workspace.read_queue(&read, &|| false, &|| ()).unwrap();
    tried.into_inner()
}

#[test]
fn a_failed_file_is_tried_again_only_after_it_changes() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let corrupt = indexed(&workspace, "a.pdf", CORRUPT);

    let first = tried(&workspace);
    let unchanged = tried(&workspace);
    indexed(&workspace, "a.pdf", b"%PDF-1.7\nstill nothing else");
    let changed = tried(&workspace);

    assert_eq!(
        [first, unchanged, changed],
        [vec![corrupt], vec![], vec![corrupt]]
    );
}

#[test]
fn the_queue_stops_when_cancelled() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let first = indexed(&workspace, "a.md", NOTE);
    indexed(&workspace, "b.md", NOTE);
    let tried = RefCell::new(Vec::new());
    let read = |id| {
        tried.borrow_mut().push(id);
        Ok(())
    };
    let cancelled = || !tried.borrow().is_empty();

    workspace.read_queue(&read, &cancelled, &|| ()).unwrap();

    assert_eq!(tried.into_inner(), [first]);
}

/// When each report came, over a queue whose documents take 400 ms each.
fn reports(env: &TestEnv, workspace: &Workspace, outcome: fn() -> Result<()>) -> Vec<i64> {
    let reports = RefCell::new(Vec::new());
    let read = |_| {
        env.clock.set(env.clock.now_millis() + 400);
        outcome()
    };
    let report = || reports.borrow_mut().push(env.clock.now_millis());
    workspace.read_queue(&read, &|| false, &report).unwrap();
    reports.into_inner()
}

#[test]
fn changes_are_reported_at_most_once_per_second_and_at_the_end() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    for name in ["a.md", "b.md", "c.md", "d.md", "e.md"] {
        indexed(&workspace, name, NOTE);
    }

    env.clock.set(1_000);
    let read = reports(&env, &workspace, || Ok(()));
    let failed = reports(&env, &workspace, || Err(Error::NoWorkspaceOpen));

    assert_eq!([read, failed], [vec![1_400, 2_600, 3_000], vec![]]);
}

fn cached_extra(workspace: &Workspace, id: Uuid) -> Option<String> {
    let sql = "SELECT extra FROM document_metadata WHERE document_id = ?1";
    let row = workspace
        .conn()
        .query_row(sql, [id.to_string()], |row| row.get(0));
    row.optional().unwrap()
}

/// Puts the row of `id` back as `extra` had it, or drops it.
fn leave_row(workspace: &Workspace, id: Uuid, extra: Option<String>) {
    let sql = match extra {
        Some(_) => "UPDATE document_metadata SET extra = ?2 WHERE document_id = ?1",
        None => "DELETE FROM document_metadata WHERE document_id = ?1 AND ?2 IS NULL",
    };
    let params = rusqlite::params![id.to_string(), extra];
    workspace.conn().execute(sql, params).unwrap();
}

/// Runs the queue as a process that dies while reading `id`: its row is
/// left as it was when the reading began. Tells what the queue tried.
fn interrupted(workspace: &Workspace, id: Uuid) -> Vec<Uuid> {
    let (tried, left) = (RefCell::new(Vec::new()), RefCell::new(None));
    let read = |id| {
        tried.borrow_mut().push(id);
        left.replace(cached_extra(workspace, id));
        Err(Error::NoWorkspaceOpen)
    };
    workspace.read_queue(&read, &|| false, &|| ()).unwrap();
    if !tried.borrow().is_empty() {
        leave_row(workspace, id, left.into_inner());
    }
    tried.into_inner()
}

#[test]
fn a_file_that_interrupted_the_queue_twice_is_left_out() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let note = indexed(&workspace, "a.md", NOTE);

    let none_before = interrupted(&workspace, note);
    let one_before = interrupted(&workspace, note);
    let two_before = interrupted(&workspace, note);
    indexed(&workspace, "a.md", b"---\ntitle: Outra tese\n---\n");
    let changed = interrupted(&workspace, note);

    assert_eq!(
        [none_before, one_before, two_before, changed],
        [vec![note], vec![note], vec![], vec![note]]
    );
}

#[test]
fn a_clock_set_back_does_not_silence_the_reports() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    for name in ["a.md", "b.md", "c.md"] {
        indexed(&workspace, name, NOTE);
    }
    let times = RefCell::new(vec![400, 500, 10_000]);
    let read = |_| {
        env.clock.set(times.borrow_mut().pop().unwrap());
        Ok(())
    };
    let reports = RefCell::new(Vec::new());
    let report = || reports.borrow_mut().push(env.clock.now_millis());

    workspace.read_queue(&read, &|| false, &report).unwrap();

    assert_eq!(reports.into_inner(), [10_000, 500, 400]);
}

#[test]
fn a_file_that_cannot_be_opened_is_not_marked_as_failed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let corrupt = indexed(&workspace, "a.pdf", CORRUPT);
    let note = indexed(&workspace, "b.md", NOTE);

    let denied = || Error::io(workspace.root(), ErrorKind::PermissionDenied);
    let first = tried_failing(&workspace, note, &denied);
    let busy = || Error::database(workspace.root(), rusqlite::Error::InvalidQuery);
    let second = tried_failing(&workspace, note, &busy);
    let third = tried_failing(&workspace, note, &denied);
    read_all(&workspace);

    assert_eq!(
        [first, second, third],
        [vec![corrupt, note], vec![note], vec![note]]
    );
    assert_eq!(cached_title(&workspace, note).as_deref(), Some("Tese"));
}

/// Runs the queue with `locked` failing with `error`, and tells what it tried.
fn tried_failing(workspace: &Workspace, locked: Uuid, error: &dyn Fn() -> Error) -> Vec<Uuid> {
    let tried = RefCell::new(Vec::new());
    let read = |id| {
        tried.borrow_mut().push(id);
        if id == locked {
            return Err(error());
        }
        workspace.document_metadata(id).map(drop)
    };
    workspace.read_queue(&read, &|| false, &|| ()).unwrap();
    tried.into_inner()
}

/// Turns the mark at `path` of `extra` into one of the first extraction.
fn age_mark(workspace: &Workspace, id: Uuid, path: &str) {
    let sql = format!("UPDATE document_metadata SET extra = json_set(extra, '{path}', 1)");
    update(workspace, &sql, "document_id", id);
}

#[test]
fn a_newer_extraction_version_retries_a_failed_file() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let corrupt = indexed(&workspace, "a.pdf", CORRUPT);
    read_all(&workspace);
    let note = indexed(&workspace, "b.md", NOTE);
    interrupted(&workspace, note);
    interrupted(&workspace, note);

    let current = tried(&workspace);
    age_mark(&workspace, corrupt, r#"$."folio:failed""#);
    age_mark(&workspace, note, r#"$."folio:attempts".extraction"#);
    let newer = tried(&workspace);

    assert_eq!([current, newer], [vec![], vec![corrupt, note]]);
}

#[test]
fn a_failed_file_still_looks_unread_to_properties_and_library() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let corrupt = indexed(&workspace, "a.pdf", CORRUPT);
    read_all(&workspace);

    let error = workspace.document_metadata(corrupt);
    let properties = workspace.document_properties(corrupt).unwrap();
    let library = workspace.query_library(&LibraryQuery::default()).unwrap();
    let listed = &library.documents[0];

    assert_eq!(
        (
            matches!(error, Err(Error::ReadFailed(_))),
            properties.metadata,
            listed.name.as_str(),
            listed.author.as_deref(),
        ),
        (true, None, "a.pdf", None)
    );
}

/// A pass on another thread, stopped before reading its document until told
/// to go on; the second channel tells when it ends.
fn paused_pass(workspace: &Arc<Workspace>) -> (Sender<()>, Receiver<()>) {
    let ((reading, begun), (go, told)) = (channel(), channel());
    let ended = on_another_thread(workspace, move |workspace| {
        let read = |id| {
            reading.send(()).unwrap();
            told.recv_timeout(FINISHES_WITHIN).unwrap();
            workspace.document_metadata(id).map(drop)
        };
        workspace.read_queue(&read, &|| false, &|| ()).unwrap();
    });
    begun.recv_timeout(FINISHES_WITHIN).unwrap();
    (go, ended)
}

#[test]
fn metadata_read_during_a_batch_survives_its_rollback() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let id = indexed(&workspace, "tese.md", NOTE);
    let (go, pass) = paused_pass(&workspace);

    let batch = workspace.begin_batch().unwrap();
    go.send(()).unwrap();
    let during = pass.recv_timeout(STILL_WAITING);
    drop(batch);
    let after = pass.recv_timeout(FINISHES_WITHIN);

    let cached = (cached_title(&workspace, id), cached_extra(&workspace, id));
    assert_eq!(cached.0, Some("Tese".to_string()));
    assert!(!cached.1.unwrap().contains("folio:attempts"));
    assert_eq!((during, after), (Err(RecvTimeoutError::Timeout), Ok(())));
}
