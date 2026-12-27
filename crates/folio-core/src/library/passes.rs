//! When the metadata pass runs (spec 17, "Metadados sem espera").

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::{io, thread};

use rusqlite::Connection;

use crate::workspace::Workspace;

type Start = Arc<dyn Fn() -> io::Result<()> + Send + Sync>;

/// The claim of the pass that runs: a panic of the pass gives it back.
struct Claim<'a>(&'a Passes);

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        if thread::panicking() {
            self.0.give_back();
        }
    }
}

/// The metadata passes of a workspace.
///
/// Lock order: the database connection, then this state. A batch holds and lets
/// go under the connection; nothing here locks it with the state locked.
#[derive(Default)]
pub(crate) struct Passes(Mutex<State>);

#[derive(Default)]
struct State {
    start: Option<Start>,
    /// A pass was started, or is about to: no other one is.
    claimed: bool,
    /// Something was asked for since the current pass began.
    again: bool,
    /// The workspace was replaced: no pass is due anymore.
    stopped: bool,
    /// A batch of the index is open: requests are only noted.
    held: bool,
    /// Something was asked for while held.
    wanted: bool,
}

impl State {
    /// Claims a pass and returns what starts it; `None` when there is one
    /// already, which is left to run once more, or the workspace was replaced.
    fn claim(&mut self) -> Option<Start> {
        if self.stopped {
            return None;
        }
        if self.held {
            self.wanted = true;
            return None;
        }
        if self.claimed {
            self.again = true;
            return None;
        }
        let start = self.start.clone()?;
        self.claimed = true;
        Some(start)
    }

    /// Lets the claimed pass begin. During a batch it gives the claim back
    /// instead, and the end of the batch asks again.
    fn begin(&mut self) -> bool {
        if self.held {
            self.claimed = false;
            self.wanted = true;
            return false;
        }
        // What was asked for until here is read by the pass that begins.
        self.again = false;
        true
    }

    /// Releases the claim, unless one more pass was asked for.
    fn release(&mut self) -> bool {
        self.claimed = self.again;
        !self.again
    }
}

impl Passes {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn listen(&self, start: Start) {
        self.state().start = Some(start);
        self.request();
    }

    /// Runs `pass`, and once more if it was asked for meanwhile.
    fn run(&self, pass: &dyn Fn()) {
        let _claim = Claim(self);
        loop {
            if !self.state().begin() {
                return;
            }
            pass();
            // Checked and released under one lock: no request falls between.
            if self.state().release() {
                return;
            }
        }
    }

    /// Notes the requests of every thread, starting nothing, until
    /// [`Self::let_go`]: a pass shares the connection of the open batch.
    pub(crate) fn hold(&self) {
        self.state().held = true;
    }

    /// Ends the hold and tells whether to [`Self::request`] a pass, which the
    /// caller does with the connection unlocked. After a rollback it always
    /// does: a pass may have written what was just undone.
    #[must_use]
    pub(crate) fn let_go(&self, rolled_back: bool) -> bool {
        let mut state = self.state();
        state.held = false;
        std::mem::take(&mut state.wanted) || rolled_back
    }

    /// Cancels the pass under way and refuses the next ones.
    pub(crate) fn stop(&self) {
        self.state().stopped = true;
    }

    fn stopped(&self) -> bool {
        self.state().stopped
    }

    /// Asks for a pass: the index has something new to read.
    pub(crate) fn request(&self) {
        let start = self.state().claim();
        // Called with the lock released: `start` may come back here.
        let Some(Err(error)) = start.map(|start| start()) else {
            return;
        };
        log::warn!("cannot start the metadata pass: {error}");
        self.give_back();
    }

    /// Releases the claim of a pass that did not run to its end. What was asked
    /// for meanwhile is asked again; otherwise the next request tries again.
    fn give_back(&self) {
        let again = {
            let mut state = self.state();
            state.claimed = false;
            std::mem::take(&mut state.again)
        };
        // With the lock released. `again` was taken, so this repeats only for a
        // new request: a start that always fails does not spin.
        if again {
            self.request();
        }
    }
}

impl Workspace {
    /// [`Self::update_index_after_disk`] for a change of paths. It asks for a
    /// pass: one may have looked for a file at the old path, even one that has
    /// ended before the index learned of the new one.
    pub(crate) fn update_paths_after_disk(
        &self,
        update: impl FnOnce(&mut Connection) -> rusqlite::Result<()>,
    ) {
        self.update_index_after_disk(update);
        self.passes.request();
    }

    /// `start` is called each time a pass is due; it has to call
    /// [`Self::run_metadata_passes`] on a thread of its own.
    pub fn on_metadata_due(&self, start: impl Fn() -> io::Result<()> + Send + Sync + 'static) {
        self.passes.listen(Arc::new(start));
    }

    /// Runs the passes that are due, on the caller's thread.
    pub fn run_metadata_passes(&self, report: &dyn Fn()) {
        self.passes.run(&|| {
            let replaced = || self.passes.stopped();
            if let Err(error) = self.read_missing_metadata(&replaced, report) {
                log::warn!("metadata pass failed: {error}");
            }
        });
    }
}

#[cfg(test)]
mod tests;
