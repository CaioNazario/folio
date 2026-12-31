//! The order covers are made in, one at a time, and the wait for each one.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use uuid::Uuid;

use super::CoverMaker;
use super::cache_tests::{Fake, asked, contents, covers_dir, dying, indexed, names, said};
use crate::documents::Document;
use crate::documents::test_docs::{MTIME, write_doc};
use crate::workspace::Workspace;
use crate::workspace::test_env::{FINISHES_WITHIN, TestEnv};

impl Fake {
    /// Asks on a thread of its own, so that an answer that never comes fails
    /// the test by time.
    pub(super) fn ask(&self, workspace: &Workspace, id: Uuid) -> Receiver<Option<String>> {
        let request = workspace.cover_request(id).unwrap();
        let (maker, (answer, answered)) = (self.maker.clone(), channel());
        thread::spawn(move || {
            let cover = request.cover_by(&maker);
            answer.send(cover.map(|cover| String::from_utf8(cover).unwrap()))
        });
        answered
    }
}

/// How long a drawing that hangs is waited for in these tests; the ones that
/// do not hang take far less.
const SHORT: Duration = Duration::from_millis(500);

/// A maker whose drawings of files saying "hang" go on until released, one for
/// each word sent; `ends` hears of every drawing that ends.
struct Hanging {
    fake: Fake,
    release: Sender<()>,
    ends: Receiver<()>,
}

fn hanging() -> Hanging {
    hanging_for(SHORT).0
}

/// [`hanging`] with its own deadline, and what the maker says it waits for.
fn hanging_for(deadline: Duration) -> (Hanging, Receiver<&'static str>) {
    let (release, released) = channel();
    let ((ended, ends), (waited, events)) = (channel(), channel());
    let released = Mutex::new(released);
    let (mut maker, drawn) = counting(deadline, move |text| {
        if text.contains("hang") {
            wait_for(&released);
        }
    });
    maker.report_ends(ended);
    maker.report_waits(waited);
    let maker = Arc::new(maker);
    let fake = Fake { maker, drawn };
    let hanging = Hanging {
        fake,
        release,
        ends,
    };
    (hanging, events)
}

/// A maker whose covers say what the file holds, after `meanwhile` is done
/// with that, and how many it drew.
fn counting(
    deadline: Duration,
    meanwhile: impl Fn(&str) + Send + Sync + 'static,
) -> (CoverMaker, Arc<AtomicUsize>) {
    let drawn = Arc::new(AtomicUsize::new(0));
    let count = drawn.clone();
    let draw = move |_: &Document, file: File, _: &Path| {
        count.fetch_add(1, Ordering::SeqCst);
        let text = contents(file);
        meanwhile(&text);
        Ok(Some(format!("cover of {text}").into_bytes()))
    };
    (CoverMaker::new(draw, deadline), drawn)
}

/// Waits for one word, or for the sender to be gone.
fn wait_for(released: &Mutex<Receiver<()>>) {
    let released = released.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = released.recv();
}

impl Hanging {
    fn answer(&self, workspace: &Workspace, id: Uuid) -> Option<String> {
        let answered = self.fake.ask(workspace, id);
        answered
            .recv_timeout(FINISHES_WITHIN)
            .expect("an answer in time")
    }

    /// Lets one hung drawing end, and waits until it has.
    fn release_one(&self) {
        self.release.send(()).unwrap();
        self.ends.recv_timeout(FINISHES_WITHIN).unwrap();
    }
}

#[test]
fn a_cover_that_never_ends_does_not_hold_the_others() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let stuck = indexed(&workspace, "a.pdf", "hang");
    let other = indexed(&workspace, "b.pdf", "other");
    let hanging = hanging();
    assert_eq!(hanging.answer(&workspace, stuck), None);
    assert_eq!(hanging.answer(&workspace, other), said("other"));
    // The end of that drawing is out of the way of the hung one's.
    hanging.ends.recv_timeout(FINISHES_WITHIN).unwrap();
    // Not tried again in this session; the mark stays for the next one.
    assert_eq!(hanging.answer(&workspace, stuck), None);
    assert_eq!(hanging.fake.drawn(), 2);
    let mark = format!("{stuck}-13-{MTIME}.try1");
    assert!(names(&covers_dir(&workspace)).contains(&mark));
    // The drawing left behind does not keep the workspace open.
    drop(workspace);
    let workspace = env.open_workspace();
    // When it ends late, its cover is used and the mark leaves.
    hanging.release_one();
    assert_eq!(hanging.answer(&workspace, stuck), said("hang"));
    assert_eq!(hanging.fake.drawn(), 2);
    assert!(!names(&covers_dir(&workspace)).contains(&mark));
}

/// Whether the covers folder has anything of the document `id`.
fn is_in_the_folder(workspace: &Workspace, id: Uuid) -> bool {
    let id = id.to_string();
    let names = names(&covers_dir(workspace));
    names.iter().any(|name| name.starts_with(&id))
}

#[test]
fn covers_stop_being_made_while_two_never_end() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let cached = indexed(&workspace, "a.pdf", "cached");
    let first = indexed(&workspace, "b.pdf", "hang1");
    let second = indexed(&workspace, "c.pdf", "hang2");
    let waiting = indexed(&workspace, "d.pdf", "waiting");
    let hanging = hanging();
    assert_eq!(hanging.answer(&workspace, cached), said("cached"));
    hanging.ends.recv_timeout(FINISHES_WITHIN).unwrap();
    let answers = [first, second, waiting].map(|id| hanging.answer(&workspace, id));
    assert_eq!(answers, [None, None, None]);
    assert_eq!(hanging.fake.drawn(), 3);
    assert_eq!(hanging.answer(&workspace, cached), said("cached"));
    // Not even marked: it was never tried.
    assert!(!is_in_the_folder(&workspace, waiting));
    hanging.release_one();
    assert_eq!(hanging.answer(&workspace, waiting), said("waiting"));
    assert_eq!(hanging.fake.drawn(), 4);
    hanging.release_one();
}

/// A maker whose drawings wait to be released. `events` says "began" for each
/// drawing and "waits" for each request that waits for its turn.
struct Held {
    fake: Fake,
    release: Sender<()>,
    events: Receiver<&'static str>,
}

fn held() -> Held {
    let (release, released) = channel();
    let (event, events) = channel();
    let (released, began) = (Mutex::new(released), Mutex::new(event.clone()));
    let (mut maker, drawn) = counting(FINISHES_WITHIN * 3, move |_| {
        began.lock().unwrap().send("began").unwrap();
        wait_for(&released);
    });
    maker.report_waits(event);
    let maker = Arc::new(maker);
    let fake = Fake { maker, drawn };
    Held {
        fake,
        release,
        events,
    }
}

impl Held {
    fn event(&self) -> &'static str {
        self.events
            .recv_timeout(FINISHES_WITHIN)
            .expect("an event in time")
    }
}

fn answered(answer: &Receiver<Option<String>>) -> Option<String> {
    answer
        .recv_timeout(FINISHES_WITHIN)
        .expect("an answer in time")
}

#[test]
fn two_requests_for_the_same_cover_make_it_once() {
    // With a cache, and with a file where the folder goes.
    for cache_refused in [false, true] {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let id = indexed(&workspace, "a.pdf", "one");
        if cache_refused {
            fs::write(covers_dir(&workspace), "in the way").unwrap();
        }
        let held = held();
        let first = held.fake.ask(&workspace, id);
        assert_eq!(held.event(), "began");
        let second = held.fake.ask(&workspace, id);
        assert_eq!(held.event(), "waits");
        held.release.send(()).unwrap();
        assert_eq!(answered(&first), said("one"));
        assert_eq!(answered(&second), said("one"));
        assert_eq!(held.fake.drawn(), 1);
    }
}

#[test]
fn a_cached_cover_does_not_wait_for_the_one_being_made() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let cached = indexed(&workspace, "a.pdf", "cached");
    let slow = indexed(&workspace, "b.pdf", "slow");
    let next = indexed(&workspace, "c.pdf", "next");
    let held = held();
    held.release.send(()).unwrap();
    assert_eq!(answered(&held.fake.ask(&workspace, cached)), said("cached"));
    assert_eq!(held.event(), "began");
    let being_made = held.fake.ask(&workspace, slow);
    assert_eq!(held.event(), "began");
    assert_eq!(answered(&held.fake.ask(&workspace, cached)), said("cached"));
    // One that is not in the cache does wait: covers are drawn one at a time.
    let queued = held.fake.ask(&workspace, next);
    assert_eq!(held.event(), "waits");
    assert_eq!(held.fake.drawn(), 2);
    held.release.send(()).unwrap();
    held.release.send(()).unwrap();
    assert_eq!(answered(&being_made), said("slow"));
    assert_eq!(answered(&queued), said("next"));
}

/// A maker whose file is replaced while its cover is being drawn.
fn replaced_while_drawing() -> Fake {
    let drawn = Arc::new(AtomicUsize::new(0));
    let draw = |_: &Document, file: File, path: &Path| {
        let cover = format!("cover of {}", contents(file));
        fs::write(path, "%PDF-1.7 replaced").unwrap();
        Ok(Some(cover.into_bytes()))
    };
    let maker = Arc::new(CoverMaker::new(draw, FINISHES_WITHIN));
    Fake { maker, drawn }
}

#[test]
fn a_file_changed_while_waiting_is_not_kept_under_its_old_version() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let slow = indexed(&workspace, "a.pdf", "slow");
    let next = indexed(&workspace, "b.pdf", "next");
    let held = held();
    // One word for each drawing there could be.
    held.release.send(()).unwrap();
    held.release.send(()).unwrap();
    let first = held.fake.maker.hold_turn();
    let queued = held.fake.ask(&workspace, next);
    assert_eq!(held.event(), "waits");
    write_doc(&workspace, "b.pdf", b"%PDF-1.7 changed");
    drop(first);
    assert_eq!(answered(&queued), None);
    assert_eq!(held.fake.drawn(), 0);
    assert!(!covers_dir(&workspace).exists());
    // Changed while drawing: answered, and kept under neither version.
    let answer = replaced_while_drawing().ask(&workspace, slow);
    assert_eq!(answered(&answer), said("slow"));
    assert_eq!(names(&covers_dir(&workspace)), [""; 0]);
}

#[test]
fn a_late_cover_does_not_remove_a_newer_one() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "hang");
    let hanging = hanging();
    assert_eq!(hanging.answer(&workspace, id), None);
    assert_eq!(indexed(&workspace, "a.pdf", "newer"), id);
    assert_eq!(hanging.answer(&workspace, id), said("newer"));
    hanging.ends.recv_timeout(FINISHES_WITHIN).unwrap();
    hanging.release_one();
    let newer = format!("{id}-14-{MTIME}.cover");
    assert_eq!(names(&covers_dir(&workspace)), [newer]);
}

#[test]
fn a_clean_exit_does_not_count_as_an_interruption() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let left = indexed(&workspace, "a.pdf", "hang1");
    let current = indexed(&workspace, "b.pdf", "hang2");
    let later = indexed(&workspace, "c.pdf", "later");
    // `current` was interrupted once before: that one still counts.
    asked(&dying(), &workspace, current);
    let leaving = exiting();
    let answer = leaving.begin(&workspace, left);
    assert_eq!(answer.recv_timeout(FINISHES_WITHIN), Ok(None));
    // Another maker, with nothing left behind, so that `current` is marked.
    let exiting = exiting();
    let _under_way = exiting.begin(&workspace, current);
    let marked = format!("{current}-14-{MTIME}.try2");
    assert!(names(&covers_dir(&workspace)).contains(&marked));
    exiting.fake.maker.close();
    leaving.fake.maker.close();
    let marks = [left, current].map(|id| format!("{id}-14-{MTIME}.try1"));
    assert_eq!(names(&covers_dir(&workspace)), marks);
    assert_eq!(answered(&exiting.fake.ask(&workspace, later)), None);
    assert_eq!(names(&covers_dir(&workspace)), marks);
    assert_eq!(exiting.fake.drawn(), 1);
}

/// A maker whose drawings never end while it lives, and say when they begin.
struct Exiting {
    fake: Fake,
    begins: Receiver<()>,
    _release: Sender<()>,
}

/// Long enough to close the app while a drawing is still waited for.
const BEFORE_LEAVING: Duration = Duration::from_secs(2);

fn exiting() -> Exiting {
    let (release, released) = channel();
    let (began, begins) = channel();
    let released = Mutex::new(released);
    let (maker, drawn) = counting(BEFORE_LEAVING, move |_| {
        began.send(()).unwrap();
        wait_for(&released);
    });
    let maker = Arc::new(maker);
    let fake = Fake { maker, drawn };
    Exiting {
        fake,
        begins,
        _release: release,
    }
}

impl Exiting {
    /// Asks and returns once the drawing has begun.
    fn begin(&self, workspace: &Workspace, id: Uuid) -> Receiver<Option<String>> {
        let answer = self.fake.ask(workspace, id);
        self.begins.recv_timeout(FINISHES_WITHIN).unwrap();
        answer
    }
}

#[test]
fn a_cover_waits_for_a_drawing_left_behind_to_end() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let first = indexed(&workspace, "a.pdf", "hang1");
    let second = indexed(&workspace, "b.pdf", "hang2");
    let waiting = indexed(&workspace, "c.pdf", "waiting");
    // A longer deadline: a drawing is released while the next one waits.
    let (hanging, events) = hanging_for(BEFORE_LEAVING);
    let answers = [first, second].map(|id| hanging.answer(&workspace, id));
    assert_eq!(answers, [None, None]);
    let answer = hanging.fake.ask(&workspace, waiting);
    assert_eq!(events.recv_timeout(FINISHES_WITHIN), Ok("full"));
    hanging.release_one();
    assert_eq!(answered(&answer), said("waiting"));
    assert_eq!(hanging.fake.drawn(), 3);
    hanging.release_one();
}

#[test]
fn a_slow_document_is_drawn_again_once_its_drawing_ended() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "hang");
    let hanging = hanging();
    assert_eq!(hanging.answer(&workspace, id), None);
    hanging.release_one();
    // Its cover is lost with the folder, so it has to be drawn again.
    fs::remove_dir_all(covers_dir(&workspace)).unwrap();
    hanging.release.send(()).unwrap();
    assert_eq!(hanging.answer(&workspace, id), said("hang"));
    assert_eq!(hanging.fake.drawn(), 2);
}

#[test]
fn a_cover_whose_drawing_could_not_start_leaves_no_mark() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    let (mut maker, drawn) = counting(SHORT, |_| {});
    maker.refuse_threads();
    let maker = Arc::new(maker);
    assert_eq!(Fake { maker, drawn }.cover(&workspace, id), None);
    assert_eq!(names(&covers_dir(&workspace)), Vec::<String>::new());
}

/// A fake that hangs on "hang" and, drawing any other, tells what is in `dir`.
fn looking_into(dir: PathBuf) -> (Fake, Sender<()>, Receiver<Vec<String>>) {
    let ((release, released), (during, seen)) = (channel(), channel());
    let (released, during) = (Mutex::new(released), Mutex::new(during));
    let (maker, drawn) = counting(SHORT, move |text| {
        if text.contains("hang") {
            return wait_for(&released);
        }
        during.lock().unwrap().send(names(&dir)).unwrap();
    });
    let maker = Arc::new(maker);
    (Fake { maker, drawn }, release, seen)
}

#[test]
fn a_cover_drawn_beside_one_left_behind_is_not_marked() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let alone = indexed(&workspace, "a.pdf", "one");
    let stuck = indexed(&workspace, "b.pdf", "hang");
    let beside = indexed(&workspace, "c.pdf", "two");
    let (fake, release, seen) = looking_into(covers_dir(&workspace));
    assert_eq!(fake.cover(&workspace, alone), said("one"));
    let mark = format!("{alone}-12-{MTIME}.try1");
    assert!(seen.recv().unwrap().contains(&mark));
    assert_eq!(fake.cover(&workspace, stuck), None);
    assert_eq!(fake.cover(&workspace, beside), said("two"));
    let mark = format!("{beside}-12-{MTIME}.try1");
    assert!(!seen.recv().unwrap().contains(&mark));
    release.send(()).unwrap();
}
