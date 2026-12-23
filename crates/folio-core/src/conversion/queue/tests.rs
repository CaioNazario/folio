use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use super::*;
use crate::documents::test_docs::write_doc;
use crate::workspace::test_env::TestEnv;

fn indexed(workspace: &Workspace, path: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, path, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

/// The next event, failing the test after a few seconds.
fn next(events: &Receiver<ConversionEvent>) -> ConversionEvent {
    events.recv_timeout(Duration::from_secs(10)).unwrap()
}

/// The document of the next `Finished` event, past any progress.
fn finished_document(events: &Receiver<ConversionEvent>) -> Document {
    finished_output(events).0
}

/// The document and folder of the next `Finished` event, past any
/// progress.
fn finished_output(events: &Receiver<ConversionEvent>) -> (Document, Option<RelativePath>) {
    loop {
        match next(events) {
            ConversionEvent::Queued { .. }
            | ConversionEvent::Started { .. }
            | ConversionEvent::Progress { .. } => continue,
            ConversionEvent::Finished {
                document, folder, ..
            } => return (document, folder),
            other => panic!("expected Finished, got {other:?}"),
        }
    }
}

#[test]
fn job_is_queued_started_and_finished_with_its_derivative() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let txt = indexed(&workspace, "Aula.txt", b"texto\n");
    let (sender, events) = channel();
    let queue = ConversionQueue::new(move |event| sender.send(event).unwrap());

    let job = queue.enqueue(workspace.clone(), txt, Format::Md, None);

    let queued = ConversionEvent::Queued {
        job,
        document: txt,
        target: Format::Md,
    };
    assert_eq!(next(&events), queued);
    assert_eq!(next(&events), ConversionEvent::Started { job });
    let document = finished_document(&events);
    assert_eq!(document.path.display(), "Aula.md");
}

#[test]
fn single_file_conversion_finishes_without_folder() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let txt = indexed(&workspace, "Aula.txt", b"texto\n");
    let (sender, events) = channel();
    let queue = ConversionQueue::new(move |event| sender.send(event).unwrap());

    queue.enqueue(workspace.clone(), txt, Format::Md, None);

    assert_eq!(finished_output(&events).1, None);
}

/// A runner that converts into a folder of two files.
fn folder_runner(job: &Job, control: &Control) -> Result<Converted> {
    let (original, _, _) = job.workspace.open_valid(job.document)?;
    let folder = job
        .workspace
        .publish_folder_of(&original, control, |writer| {
            writer.add(std::ffi::OsStr::new("01.txt"), b"a")?;
            writer.add(std::ffi::OsStr::new("02.txt"), b"b")
        })?;
    job.workspace
        .index_published(original, super::super::Published::Folder(folder))
}

#[test]
fn finished_event_carries_folder_and_first_file() {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    let txt = indexed(&workspace, "Aula.txt", b"texto\n");
    let (sender, events) = channel();
    let emit = move |event| sender.send(event).unwrap();
    let queue = ConversionQueue::with_runner(Box::new(folder_runner), Box::new(emit));

    queue.enqueue(workspace.clone(), txt, Format::Md, None);

    let (document, folder) = finished_output(&events);
    assert_eq!(document.path.display(), "Aula/01.txt");
    assert_eq!(folder.unwrap().display(), "Aula");
}

/// A runner that ends a job as failed when `gate` receives a `()`, or as
/// cancelled once its control is cancelled.
fn gated_runner(
    gate: Mutex<Receiver<()>>,
) -> impl Fn(&Job, &Control) -> Result<Converted> + Send + Sync {
    move |job, control| loop {
        if control.is_cancelled() {
            return Err(Error::ConversionCancelled(job.document));
        }
        let opened = gate.lock().unwrap().recv_timeout(Duration::from_millis(5));
        if opened.is_ok() {
            return Err(Error::WriteFailed(job.document));
        }
    }
}

/// A queue whose jobs wait for a `()` on the returned sender before
/// finishing, or stop as cancelled once their control is cancelled.
fn gated_queue() -> (
    ConversionQueue,
    std::sync::mpsc::Sender<()>,
    Receiver<ConversionEvent>,
) {
    let (open, gate) = channel::<()>();
    let run = gated_runner(Mutex::new(gate));
    let (sender, events) = channel();
    let emit = move |event| sender.send(event).unwrap();
    (
        ConversionQueue::with_runner(Box::new(run), Box::new(emit)),
        open,
        events,
    )
}

struct Env {
    _env: TestEnv,
    workspace: Arc<Workspace>,
}

fn env() -> Env {
    let env = TestEnv::new();
    let workspace = Arc::new(env.open_workspace());
    Env {
        _env: env,
        workspace,
    }
}

fn enqueue(queue: &ConversionQueue, env: &Env) -> u32 {
    queue.enqueue(env.workspace.clone(), Uuid::from_u128(1), Format::Md, None)
}

#[test]
fn second_job_starts_only_after_first_ends() {
    let (queue, open, events) = gated_queue();
    let env = env();
    let (first, second) = (enqueue(&queue, &env), enqueue(&queue, &env));
    open.send(()).unwrap();
    open.send(()).unwrap();

    let kinds: Vec<_> = (0..6).map(|_| next(&events)).collect();

    let failed = |job| ConversionEvent::Failed {
        job,
        error: BridgeError::WriteFailed {
            id: Uuid::from_u128(1).to_string(),
        },
    };
    let started_second = kinds
        .iter()
        .position(|e| *e == ConversionEvent::Started { job: second });
    let failed_first = kinds.iter().position(|e| *e == failed(first));
    assert!(failed_first.unwrap() < started_second.unwrap(), "{kinds:?}");
    assert_eq!(kinds.last(), Some(&failed(second)));
}

#[test]
fn queue_reports_failure_when_a_job_panics() {
    let (sender, events) = channel();
    let emit = move |event| sender.send(event).unwrap();
    let run = |_: &Job, _: &Control| -> Result<Converted> { panic!("broken converter") };
    let queue = ConversionQueue::with_runner(Box::new(run), Box::new(emit));

    let job = enqueue(&queue, &env());

    assert!(matches!(next(&events), ConversionEvent::Queued { .. }));
    assert_eq!(next(&events), ConversionEvent::Started { job });
    let error = BridgeError::WriteFailed {
        id: Uuid::from_u128(1).to_string(),
    };
    assert_eq!(next(&events), ConversionEvent::Failed { job, error });
}

#[test]
fn queue_runs_next_job_after_a_panic() {
    let (sender, events) = channel();
    let emit = move |event| sender.send(event).unwrap();
    let run = |job: &Job, _: &Control| -> Result<Converted> {
        assert!(job.id > 1, "broken converter");
        Err(Error::ConversionCancelled(job.document))
    };
    let queue = ConversionQueue::with_runner(Box::new(run), Box::new(emit));
    let env = env();

    let (_, second) = (enqueue(&queue, &env), enqueue(&queue, &env));

    // Two `Queued`, then `Started` and the end of each job.
    let kinds: Vec<_> = (0..6).map(|_| next(&events)).collect();
    assert!(kinds.contains(&ConversionEvent::Started { job: second }));
    assert_eq!(
        kinds.last(),
        Some(&ConversionEvent::Cancelled { job: second })
    );
}

#[test]
fn cancelling_waiting_job_removes_it_without_starting() {
    let (queue, open, events) = gated_queue();
    let env = env();
    let (first, second) = (enqueue(&queue, &env), enqueue(&queue, &env));

    queue.cancel(second);
    open.send(()).unwrap();

    let kinds: Vec<_> = (0..5).map(|_| next(&events)).collect();
    assert!(kinds.contains(&ConversionEvent::Cancelled { job: second }));
    assert!(!kinds.contains(&ConversionEvent::Started { job: second }));
    assert!(matches!(kinds.last(), Some(ConversionEvent::Failed { job, .. }) if *job == first));
}

#[test]
fn cancelling_running_job_stops_it_as_cancelled() {
    let (queue, _open, events) = gated_queue();
    let env = env();
    let job = enqueue(&queue, &env);
    assert!(matches!(next(&events), ConversionEvent::Queued { .. }));
    assert_eq!(next(&events), ConversionEvent::Started { job });

    queue.cancel(job);

    assert_eq!(next(&events), ConversionEvent::Cancelled { job });
}

#[test]
fn job_progress_reaches_events() {
    let env = env();
    let pdf = indexed(
        &env.workspace,
        "Ata.pdf",
        &crate::readers::test_pdf::pdf(&[vec![crate::readers::test_pdf::text("Ata", 72.0, 700.0)]]),
    );
    let (sender, events) = channel();
    let queue = ConversionQueue::new(move |event| sender.send(event).unwrap());

    let job = queue.enqueue(env.workspace.clone(), pdf, Format::Txt, None);

    let progress = (0..4).map(|_| next(&events)).find(|e| {
        matches!(e, ConversionEvent::Progress { progress, .. } if progress.fraction == Some(1.0))
    });
    assert!(matches!(progress, Some(ConversionEvent::Progress { job: j, .. }) if j == job));
}
