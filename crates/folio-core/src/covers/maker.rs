//! Making covers (spec 17, "Capas" and "Cache"). Each drawing runs on a thread
//! of its own and is waited for only so long: one that never ends is left
//! behind, since a thread cannot be killed.

use std::fs::File;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::TryLockError;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use super::document_cover;
use super::left_behind::LeftBehind;
use super::shelf::{Key, Shelf};
use crate::documents::Document;
use crate::{Error, Result};

/// What draws a cover: [`document_cover`], or a fake in the tests.
type Draw = dyn Fn(&Document, File, &Path) -> Result<Option<Vec<u8>>> + Send + Sync;

/// What the last turn made, for who waited for that same cover: the only way
/// to share it when the folder keeps nothing.
struct Made {
    number: u64,
    key: Key,
    cover: Option<Vec<u8>>,
}

/// The drawing that is waited for, as closing the app has to know it.
#[derive(Default)]
struct UnderWay {
    /// The app is closing: nothing else begins.
    closed: bool,
    /// Where its mark is, to take out if the app closes on purpose.
    mark: Option<(Shelf, PathBuf)>,
}

impl UnderWay {
    fn take_out_mark(&mut self) {
        if let Some((shelf, mark)) = self.mark.take() {
            shelf.remove_mark(mark);
        }
    }
}

/// Makes the covers of the library.
pub(super) struct CoverMaker {
    draw: Arc<Draw>,
    /// How long one cover is waited for.
    deadline: Duration,
    /// One cover at a time: drawing costs memory.
    turn: Mutex<Option<Made>>,
    /// How many covers the turns have made.
    made: AtomicU64,
    under_way: Mutex<UnderWay>,
    /// The drawings that outlasted the wait and still run.
    left_behind: Arc<LeftBehind>,
    #[cfg(test)]
    ends: Option<std::sync::mpsc::Sender<()>>,
    #[cfg(test)]
    waits: Option<std::sync::mpsc::Sender<&'static str>>,
    /// Makes [`CoverMaker::spawn`] fail, as a system out of threads does.
    #[cfg(test)]
    refuses_threads: bool,
}

/// One cover to draw: all the thread that draws it takes.
pub(super) struct Job {
    pub(super) doc: Document,
    /// The workspace directory, which what is read must not leave.
    pub(super) root: PathBuf,
    pub(super) path: PathBuf,
    pub(super) key: Key,
    pub(super) shelf: Shelf,
}

impl Job {
    /// Draws the cover, takes its marks out and keeps it. A failure to read the
    /// file is not kept: it is tried again.
    fn make(&self, draw: &Draw) -> Option<Vec<u8>> {
        let drawn = File::open(&self.path)
            .map_err(|e| Error::io(&self.path, e))
            .and_then(|file| draw(&self.doc, file, &self.path));
        self.shelf.unmark(&self.key);
        let cover = drawn.inspect_err(|e| log::warn!("cannot read a cover: {e}"));
        let cover = cover.ok()?;
        // What was drawn from a file that changed meanwhile is answered only.
        if self.key.is_on_disk(&self.root, &self.path) {
            self.shelf.keep(&self.key, cover.as_deref());
        }
        cover
    }
}

/// The end of a drawing, even by a panic, as its thread tells it.
struct Ending {
    /// Set by whoever comes first: the end, or the one who stops waiting.
    settled: Arc<AtomicBool>,
    key: Key,
    left_behind: Arc<LeftBehind>,
    #[cfg(test)]
    ends: Option<std::sync::mpsc::Sender<()>>,
}

impl Drop for Ending {
    fn drop(&mut self) {
        if self.settled.swap(true, Ordering::SeqCst) {
            self.left_behind.remove(&self.key);
        }
        #[cfg(test)]
        if let Some(ends) = &self.ends {
            let _ = ends.send(());
        }
    }
}

/// A drawing under way, as the one who waits for it sees it.
struct Drawing {
    key: Key,
    cover: Receiver<Option<Vec<u8>>>,
    settled: Arc<AtomicBool>,
}

/// How long a cover is waited for: some PDFs never end drawing.
const DEADLINE: Duration = Duration::from_secs(20);

impl CoverMaker {
    /// The one maker of the process: its turn and what it left behind hold
    /// across workspaces, since the memory they cost is the same.
    pub(super) fn of_the_app() -> &'static Self {
        static MAKER: LazyLock<CoverMaker> =
            LazyLock::new(|| CoverMaker::new(document_cover, DEADLINE));
        &MAKER
    }

    pub(super) fn new(
        draw: impl Fn(&Document, File, &Path) -> Result<Option<Vec<u8>>> + Send + Sync + 'static,
        deadline: Duration,
    ) -> Self {
        Self {
            draw: Arc::new(draw),
            deadline,
            turn: Mutex::default(),
            made: AtomicU64::default(),
            under_way: Mutex::default(),
            left_behind: Arc::default(),
            #[cfg(test)]
            ends: None,
            #[cfg(test)]
            waits: None,
            #[cfg(test)]
            refuses_threads: false,
        }
    }

    /// Sends to `ends` each time a drawing ends.
    #[cfg(test)]
    pub(super) fn report_ends(&mut self, ends: std::sync::mpsc::Sender<()>) {
        self.ends = Some(ends);
    }

    /// Sends "waits" to `events` when a request has to wait for its turn.
    #[cfg(test)]
    pub(super) fn report_waits(&mut self, events: std::sync::mpsc::Sender<&'static str>) {
        self.waits = Some(events);
    }

    /// The app is closing on purpose: what is being drawn was not interrupted
    /// by the document, so its mark leaves, and nothing else begins.
    pub(super) fn close(&self) {
        let mut under_way = self.under_way();
        under_way.closed = true;
        under_way.take_out_mark();
    }

    #[cfg(test)]
    pub(super) fn refuse_threads(&mut self) {
        self.refuses_threads = true;
    }

    fn under_way(&self) -> MutexGuard<'_, UnderWay> {
        self.under_way
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Marks that the drawing of `job` begins; `false` once the app is closing.
    fn begin(&self, job: &Job) -> bool {
        // One lock for both, so closing never misses a mark just made.
        let mut under_way = self.under_way();
        if under_way.closed {
            return false;
        }
        // One left behind may still take the app down: no blame for this one.
        let alone = self.left_behind.is_empty();
        let mark = alone.then(|| job.shelf.mark(&job.key)).flatten();
        under_way.mark = mark.map(|mark| (job.shelf.clone(), mark));
        true
    }

    /// Takes the turn, so that the next request has to wait.
    #[cfg(test)]
    pub(super) fn hold_turn(&self) -> impl Drop + '_ {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The cover of `job`, one at a time. Who waited for the same one takes
    /// what was made meanwhile.
    pub(super) fn make(&self, job: Job) -> Option<Vec<u8>> {
        let before = self.made.load(Ordering::SeqCst);
        let mut last = self.take_turn();
        let shared = |made: &&Made| made.number > before && made.key == job.key;
        if let Some(made) = last.as_ref().filter(shared) {
            return made.cover.clone();
        }
        // It may have been kept between the first look and the turn.
        if let Some(kept) = job.shelf.read(&job.key) {
            return kept;
        }
        let key = job.key;
        let cover = self.draw_now(job);
        *last = Some(self.made_of(key, &cover));
        cover
    }

    fn made_of(&self, key: Key, cover: &Option<Vec<u8>>) -> Made {
        Made {
            number: self.made.fetch_add(1, Ordering::SeqCst) + 1,
            key,
            cover: cover.clone(),
        }
    }

    fn take_turn(&self) -> MutexGuard<'_, Option<Made>> {
        #[cfg(test)]
        if let (Some(waits), Err(TryLockError::WouldBlock)) = (&self.waits, self.turn.try_lock()) {
            let _ = waits.send("waits");
        }
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The cover of `job`, unless its drawing is not to be tried or outlasts
    /// the wait.
    fn draw_now(&self, job: Job) -> Option<Vec<u8>> {
        if self.is_not_to_be_drawn(&job) || !self.has_room() {
            return None;
        }
        // The file may have changed while this one waited.
        if !job.key.is_on_disk(&job.root, &job.path) {
            return None;
        }
        if !self.begin(&job) {
            return None;
        }
        let Some(drawing) = self.start(job) else {
            // Nothing was drawn, so nothing was interrupted.
            self.under_way().take_out_mark();
            return None;
        };
        let cover = self.wait(drawing);
        // Ended: closing the app has no mark of it to touch.
        self.under_way().mark = None;
        cover
    }

    fn is_not_to_be_drawn(&self, job: &Job) -> bool {
        job.shelf.gave_up(&job.key) || self.left_behind.has(&job.key)
    }

    /// Whether there is room for one more drawing, waiting for it as long as
    /// for a cover.
    fn has_room(&self) -> bool {
        #[cfg(test)]
        if let (Some(waits), true) = (&self.waits, self.left_behind.is_full()) {
            let _ = waits.send("full");
        }
        self.left_behind.wait_for_room(self.deadline)
    }

    fn start(&self, job: Job) -> Option<Drawing> {
        let (answer, cover) = channel();
        let (key, draw) = (job.key, self.draw.clone());
        let ending = self.ending(key);
        let settled = ending.settled.clone();
        let spawned = self.spawn(move || {
            let _ending = ending;
            // Nobody listens once the wait is over.
            let _ = answer.send(job.make(&*draw));
        });
        if let Err(error) = spawned {
            log::warn!("cannot start drawing a cover: {error}");
            return None;
        }
        Some(Drawing {
            key,
            cover,
            settled,
        })
    }

    fn spawn(&self, work: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
        #[cfg(test)]
        if self.refuses_threads {
            return Err(std::io::Error::other("no threads"));
        }
        thread::Builder::new().spawn(work).map(drop)
    }

    fn ending(&self, key: Key) -> Ending {
        Ending {
            settled: Arc::default(),
            key,
            left_behind: self.left_behind.clone(),
            #[cfg(test)]
            ends: self.ends.clone(),
        }
    }

    fn wait(&self, drawing: Drawing) -> Option<Vec<u8>> {
        match drawing.cover.recv_timeout(self.deadline) {
            Ok(cover) => cover,
            Err(RecvTimeoutError::Disconnected) => None,
            Err(RecvTimeoutError::Timeout) => self.leave_behind(drawing),
        }
    }

    /// Stops waiting for `drawing`: its document is not tried again while it
    /// runs. It may have ended just now, and then its cover is taken.
    fn leave_behind(&self, drawing: Drawing) -> Option<Vec<u8>> {
        // Its mark stays from here on: closing the app must not find it.
        self.under_way().mark = None;
        // Added first: the end takes it out as soon as it is settled.
        self.left_behind.add(drawing.key);
        if drawing.settled.swap(true, Ordering::SeqCst) {
            self.left_behind.remove(&drawing.key);
            return drawing.cover.try_recv().ok().flatten();
        }
        log::warn!("a cover takes too long: left behind");
        None
    }
}
