//! The conversion queue: one conversion at a time, in a background thread,
//! in the order asked (spec 08, "Execução").

use std::any::Any;
use std::collections::VecDeque;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use super::{Control, Converted, Progress};
use crate::bridge_error::BridgeError;
use crate::documents::{Document, Format};
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::{Error, Result};

/// A conversion asked for, waiting or running.
pub struct Job {
    pub id: u32,
    pub workspace: Arc<Workspace>,
    pub document: Uuid,
    pub target: Format,
    pub password: Option<String>,
}

/// What the queue tells the UI about each job.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum ConversionEvent {
    /// Emitted before the job can start, so the UI learns which document
    /// and format each job id is.
    Queued {
        job: u32,
        document: Uuid,
        target: Format,
    },
    Started {
        job: u32,
    },
    Progress {
        job: u32,
        progress: Progress,
    },
    /// `document` is the derivative, or the first file of `folder` when the
    /// output is a folder (spec 08, "Saída em pasta").
    Finished {
        job: u32,
        document: Document,
        folder: Option<RelativePath>,
    },
    Failed {
        job: u32,
        error: BridgeError,
    },
    Cancelled {
        job: u32,
    },
}

/// Runs one job, reporting to its control.
pub type Runner = dyn Fn(&Job, &Control) -> Result<Converted> + Send + Sync;
/// Receives the queue's events.
pub type Emitter = dyn Fn(ConversionEvent) + Send + Sync;

/// The queue. Dropping it stops the worker after the running job.
pub struct ConversionQueue {
    shared: Arc<Shared>,
}

/// What the queue and its worker thread share.
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    run: Box<Runner>,
    emit: Box<Emitter>,
}

#[derive(Default)]
struct State {
    last_id: u32,
    waiting: VecDeque<Job>,
    running: Option<(u32, Arc<Control>)>,
    closed: bool,
}

impl ConversionQueue {
    /// A queue that converts with [`Workspace::convert_with`].
    pub fn new(emit: impl Fn(ConversionEvent) + Send + Sync + 'static) -> Self {
        Self::with_runner(Box::new(run_conversion), Box::new(emit))
    }

    /// A queue that runs its jobs with `run`.
    pub fn with_runner(run: Box<Runner>, emit: Box<Emitter>) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::new(State::default()),
            wake: Condvar::new(),
            run,
            emit,
        });
        let worker = shared.clone();
        thread::spawn(move || Shared::work(&worker));
        Self { shared }
    }

    /// Puts a conversion of `document` to `target` at the end of the queue
    /// and returns its job id.
    pub fn enqueue(
        &self,
        workspace: Arc<Workspace>,
        document: Uuid,
        target: Format,
        password: Option<String>,
    ) -> u32 {
        let mut state = self.shared.lock();
        state.last_id += 1;
        let id = state.last_id;
        (self.shared.emit)(ConversionEvent::Queued {
            job: id,
            document,
            target,
        });
        let job = Job {
            id,
            workspace,
            document,
            target,
            password,
        };
        state.waiting.push_back(job);
        self.shared.wake.notify_one();
        id
    }

    /// Cancels the job `id`: a waiting job leaves the queue, a running one
    /// stops at its next check.
    pub fn cancel(&self, id: u32) {
        let mut state = self.shared.lock();
        if let Some((_, control)) = state.running.as_ref().filter(|(job, _)| *job == id) {
            control.cancel();
            return;
        }
        let before = state.waiting.len();
        state.waiting.retain(|job| job.id != id);
        if state.waiting.len() < before {
            (self.shared.emit)(ConversionEvent::Cancelled { job: id });
        }
    }
}

impl Drop for ConversionQueue {
    fn drop(&mut self) {
        self.shared.lock().closed = true;
        self.shared.wake.notify_one();
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The worker: runs the jobs one by one until the queue is dropped.
    fn work(this: &Arc<Self>) {
        while let Some((job, control)) = Self::next_job(this) {
            (this.emit)(ConversionEvent::Started { job: job.id });
            let result = this.run_contained(&job, &control);
            this.lock().running = None;
            (this.emit)(finished(job.id, result));
        }
    }

    /// Runs one job, turning a panic into a failure of that job alone.
    fn run_contained(&self, job: &Job, control: &Control) -> Result<Converted> {
        // Unwind safe: the job is dropped afterwards, the core's locks
        // tolerate poison and an open transaction rolls back on drop.
        let run = AssertUnwindSafe(|| (self.run)(job, control));
        panic::catch_unwind(run).unwrap_or_else(|payload| {
            let message = panic_message(payload.as_ref());
            log::error!("conversion of {} panicked: {message}", job.document);
            Err(Error::WriteFailed(job.document))
        })
    }

    /// Waits for the next job and marks it running; `None` once closed.
    fn next_job(this: &Arc<Self>) -> Option<(Job, Arc<Control>)> {
        let mut state = this.lock();
        loop {
            if state.closed {
                return None;
            }
            if let Some(job) = state.waiting.pop_front() {
                let control = Arc::new(Self::control_for(this, job.id));
                state.running = Some((job.id, control.clone()));
                return Some((job, control));
            }
            state = this
                .wake
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// A control that forwards the progress of job `id` as events.
    fn control_for(this: &Arc<Self>, id: u32) -> Control {
        let shared = Arc::downgrade(this);
        Control::new(move |progress| {
            if let Some(shared) = shared.upgrade() {
                (shared.emit)(ConversionEvent::Progress { job: id, progress });
            }
        })
    }
}

/// The text a panic was raised with.
fn panic_message(payload: &(dyn Any + Send)) -> &str {
    let text = payload.downcast_ref::<String>().map(String::as_str);
    text.or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("no message")
}

/// The event that closes a job.
fn finished(job: u32, result: Result<Converted>) -> ConversionEvent {
    match result {
        Ok(Converted { document, folder }) => ConversionEvent::Finished {
            job,
            document,
            folder,
        },
        Err(Error::ConversionCancelled(_)) => ConversionEvent::Cancelled { job },
        Err(error) => ConversionEvent::Failed {
            job,
            error: BridgeError::from(&error),
        },
    }
}

fn run_conversion(job: &Job, control: &Control) -> Result<Converted> {
    let password = job.password.as_deref();
    job.workspace
        .convert_output(job.document, job.target, password, control)
}

#[cfg(test)]
mod tests;
