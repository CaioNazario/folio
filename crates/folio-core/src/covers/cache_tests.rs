//! The covers kept on disk, and the order they are made in (spec 17, "Cache").

use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::os::unix::fs::{FileTypeExt, PermissionsExt, symlink};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use rustix::fs::{CWD, FileType, Mode, mknodat};
use uuid::Uuid;

use super::CoverMaker;
use crate::documents::Document;
use crate::documents::test_docs::{MTIME, write_doc};
use crate::indexing::ScanOptions;
use crate::integrity::test_support::snapshot;
use crate::library::LibraryQuery;
use crate::paths::RelativePath;
use crate::workspace::Workspace;
use crate::workspace::test_env::{FINISHES_WITHIN, TestEnv};
use crate::{Error, Result};

/// A maker whose covers say what the file holds, and how many it drew.
pub(super) struct Fake {
    pub(super) maker: Arc<CoverMaker>,
    pub(super) drawn: Arc<AtomicUsize>,
}

pub(super) fn contents(mut file: File) -> String {
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();
    text
}

/// A maker that counts its drawings and answers them as `answer` says.
pub(super) fn faking(
    answer: impl Fn(File) -> Result<Option<Vec<u8>>> + Send + Sync + 'static,
) -> Fake {
    let drawn = Arc::new(AtomicUsize::new(0));
    let count = drawn.clone();
    let draw = move |_: &Document, file: File, _: &Path| {
        count.fetch_add(1, Ordering::SeqCst);
        answer(file)
    };
    let maker = Arc::new(CoverMaker::new(draw, FINISHES_WITHIN));
    Fake { maker, drawn }
}

pub(super) fn fake() -> Fake {
    faking(|file| Ok(cover_saying(file)))
}

fn cover_saying(file: File) -> Option<Vec<u8>> {
    Some(format!("cover of {}", contents(file)).into_bytes())
}

impl Fake {
    pub(super) fn cover(&self, workspace: &Workspace, id: Uuid) -> Option<String> {
        let request = workspace.cover_request(id).unwrap();
        let cover = request.cover_by(&self.maker)?;
        Some(String::from_utf8(cover).unwrap())
    }

    pub(super) fn drawn(&self) -> usize {
        self.drawn.load(Ordering::SeqCst)
    }
}

/// Writes a PDF holding `word` and indexes it.
pub(super) fn indexed(workspace: &Workspace, name: &str, word: &str) -> Uuid {
    let content = format!("%PDF-1.7 {word}");
    let path = write_doc(workspace, name, content.as_bytes());
    workspace.index_file(&path).unwrap().unwrap().id
}

pub(super) fn said(word: &str) -> Option<String> {
    Some(format!("cover of %PDF-1.7 {word}"))
}

pub(super) fn covers_dir(workspace: &Workspace) -> PathBuf {
    workspace.root().join(".folio/covers")
}

/// The names of the files in `dir`, sorted.
pub(super) fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).into_iter().flatten();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn touch(path: &Path, millis: i64) {
    let time = SystemTime::UNIX_EPOCH + Duration::from_millis(millis as u64);
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

fn reindex(workspace: &Workspace, name: &str) {
    let path = RelativePath::from_bytes(name).unwrap();
    workspace.index_file(&path).unwrap().unwrap();
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn a_cached_cover_is_returned_without_reading_the_document() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    let fake = fake();
    assert_eq!(fake.cover(&workspace, id), said("one"));
    set_mode(&workspace.root().join("a.pdf"), 0o000);
    assert_eq!(fake.cover(&workspace, id), said("one"));
    assert_eq!(fake.drawn(), 1);
    set_mode(&workspace.root().join("a.pdf"), 0o600);
    // A cache file cut short or altered never reaches the screen.
    let kept = covers_dir(&workspace).join(&names(&covers_dir(&workspace))[0]);
    let whole = fs::read(&kept).unwrap();
    let mut altered = whole.clone();
    altered[0] ^= 1;
    for damaged in [whole[..whole.len() - 1].to_vec(), altered] {
        fs::write(&kept, damaged).unwrap();
        assert_eq!(fake.cover(&workspace, id), said("one"));
        assert_eq!(fs::read(&kept).unwrap(), whole);
    }
    assert_eq!(fake.drawn(), 3);
}

#[test]
fn a_changed_file_makes_a_new_cover_and_removes_the_old_one() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    let other = indexed(&workspace, "b.pdf", "other");
    let fake = fake();
    assert_eq!(fake.cover(&workspace, id), said("one"));
    assert_eq!(fake.cover(&workspace, other), said("other"));
    // A new size, with the old time.
    indexed_as(&workspace, "a.pdf", b"%PDF-1.7 three");
    assert_eq!(fake.cover(&workspace, id), said("three"));
    let named = |id: Uuid, size: u64, at: i64| format!("{id}-{size}-{at}.cover");
    let mut kept = vec![named(id, 14, MTIME), named(other, 14, MTIME)];
    kept.sort();
    assert_eq!(names(&covers_dir(&workspace)), kept);
    // A new time, with the old size.
    touch(&workspace.root().join("a.pdf"), MTIME + 1000);
    reindex(&workspace, "a.pdf");
    assert_eq!(fake.cover(&workspace, id), said("three"));
    let mut kept = vec![named(id, 14, MTIME + 1000), named(other, 14, MTIME)];
    kept.sort();
    assert_eq!(names(&covers_dir(&workspace)), kept);
    assert_eq!(fake.drawn(), 4);
}

#[test]
fn a_document_without_cover_is_not_read_again() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    let fake = faking(|_| Ok(None));
    assert_eq!(fake.cover(&workspace, id), None);
    set_mode(&workspace.root().join("a.pdf"), 0o000);
    assert_eq!(fake.cover(&workspace, id), None);
    assert_eq!(fake.drawn(), 1);
    let [name] = <[_; 1]>::try_from(names(&covers_dir(&workspace))).unwrap();
    assert_eq!(fs::read(covers_dir(&workspace).join(name)).unwrap(), b"");
    // Once the file changes, it is read again.
    set_mode(&workspace.root().join("a.pdf"), 0o600);
    indexed_as(&workspace, "a.pdf", b"%PDF-1.7 three");
    assert_eq!(fake.cover(&workspace, id), None);
    assert_eq!(fake.drawn(), 2);
}

#[test]
fn a_failed_read_is_not_kept_as_no_cover() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    let failures = AtomicUsize::new(1);
    let fake = faking(move |file| {
        if failures.swap(0, Ordering::SeqCst) == 1 {
            return Err(Error::io(Path::new("a.pdf"), ErrorKind::Other));
        }
        Ok(cover_saying(file))
    });
    // The drawing fails to read, and then the file cannot even be opened.
    assert_eq!(fake.cover(&workspace, id), None);
    set_mode(&workspace.root().join("a.pdf"), 0o000);
    assert_eq!(fake.cover(&workspace, id), None);
    assert_eq!(names(&covers_dir(&workspace)), [""; 0]);
    set_mode(&workspace.root().join("a.pdf"), 0o600);
    assert_eq!(fake.cover(&workspace, id), said("one"));
    assert_eq!(fake.drawn(), 2);
}

/// A maker whose drawing takes the app down, as far as the cache can tell.
pub(super) fn dying() -> Fake {
    faking(|_| panic!("the app died drawing"))
}

/// Asks for the cover with `fake` and tells how often it drew, even when the
/// drawing took the asker down with it.
pub(super) fn asked(fake: &Fake, workspace: &Workspace, id: Uuid) -> usize {
    let _ = catch_unwind(AssertUnwindSafe(|| fake.cover(workspace, id)));
    fake.drawn()
}

#[test]
fn a_cover_interrupted_twice_is_not_tried_again() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    assert_eq!(asked(&dying(), &workspace, id), 1);
    assert_eq!(asked(&dying(), &workspace, id), 1);
    let third = fake();
    assert_eq!(third.cover(&workspace, id), None);
    assert_eq!(third.cover(&workspace, id), None);
    assert_eq!(third.drawn(), 0);
}

#[test]
fn a_changed_document_is_tried_again_after_interruptions() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    asked(&dying(), &workspace, id);
    asked(&dying(), &workspace, id);
    let after = fake();
    assert_eq!(after.cover(&workspace, id), None);
    indexed_as(&workspace, "a.pdf", b"%PDF-1.7 three");
    assert_eq!(after.cover(&workspace, id), said("three"));
    assert_eq!(after.drawn(), 1);
    let kept = format!("{id}-14-{MTIME}.cover");
    assert_eq!(names(&covers_dir(&workspace)), [kept]);
}

#[test]
fn a_failed_write_still_returns_the_cover() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    // A file where the folder goes: neither a mark nor a cover can be written.
    fs::write(covers_dir(&workspace), "in the way").unwrap();
    let fake = fake();
    assert_eq!(fake.cover(&workspace, id), said("one"));
    assert_eq!(fake.cover(&workspace, id), said("one"));
    assert_eq!(fake.drawn(), 2);
    assert_eq!(fs::read(covers_dir(&workspace)).unwrap(), b"in the way");
}

/// The scan of the opening, after which old covers leave.
fn scan_on_opening(workspace: &Workspace) {
    let opening = ScanOptions {
        remove_temp_files: true,
    };
    workspace.full_scan(opening, &mut |_| {}).unwrap();
}

/// Puts in the folder a cover and a mark of a document that does not exist,
/// and files that only look like them, whose names it returns.
fn plant_stale_and_foreign(workspace: &Workspace) -> Vec<String> {
    let gone = Uuid::from_u128(999);
    let stale = [
        format!("{gone}-14-{MTIME}.cover"),
        format!("{gone}-3--5.try2"),
    ];
    let foreign = [
        "notes.txt".to_string(),
        format!("{gone}.cover"),
        format!("{gone}-14-{MTIME}.jpg"),
        format!("{gone}-x-{MTIME}.cover"),
        format!("{gone}-14-.cover"),
    ];
    for name in stale.iter().chain(&foreign) {
        fs::write(covers_dir(workspace).join(name), "x").unwrap();
    }
    foreign.to_vec()
}

#[test]
fn covers_of_documents_out_of_the_index_leave_on_open() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let present = indexed(&workspace, "a.pdf", "one");
    let absent = indexed(&workspace, "b.pdf", "two");
    let fake = fake();
    assert_eq!(fake.cover(&workspace, present), said("one"));
    assert_eq!(fake.cover(&workspace, absent), said("two"));
    fs::remove_file(workspace.root().join("b.pdf")).unwrap();
    let mut kept = plant_stale_and_foreign(&workspace);
    drop(workspace);
    let workspace = env.open_workspace();
    scan_on_opening(&workspace);
    kept.push(format!("{present}-12-{MTIME}.cover"));
    kept.push(format!("{absent}-12-{MTIME}.cover"));
    kept.sort();
    assert_eq!(names(&covers_dir(&workspace)), kept);
}

/// Moves the covers folder, a stale cover added to it, out of the workspace
/// and leaves a link in its place.
fn link_covers_out(env: &TestEnv, workspace: &Workspace) -> PathBuf {
    let outside = env.dir("Outside").join("covers");
    fs::rename(covers_dir(workspace), &outside).unwrap();
    let stale = format!("{}-14-{MTIME}.cover", Uuid::from_u128(999));
    fs::write(outside.join(stale), "x").unwrap();
    symlink(&outside, covers_dir(workspace)).unwrap();
    outside
}

#[test]
fn covers_folder_as_a_symlink_is_refused_and_the_library_still_works() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    let fake = fake();
    assert_eq!(fake.cover(&workspace, id), said("one"));
    let outside = link_covers_out(&env, &workspace);
    let before = snapshot(&outside);
    // Not read, not written.
    assert_eq!(fake.cover(&workspace, id), said("one"));
    assert_eq!(fake.drawn(), 2);
    assert_eq!(snapshot(&outside), before);
    // Nothing is removed, by a new version or by opening.
    indexed_as(&workspace, "a.pdf", b"%PDF-1.7 three");
    assert_eq!(fake.cover(&workspace, id), said("three"));
    asked(&dying(), &workspace, id);
    scan_on_opening(&workspace);
    assert_eq!(snapshot(&outside), before);
    let library = workspace.query_library(&LibraryQuery::default()).unwrap();
    assert_eq!(library.documents.len(), 1);
}

#[test]
fn deleting_the_covers_folder_makes_them_again() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    let fake = fake();
    assert_eq!(fake.cover(&workspace, id), said("one"));
    fs::remove_dir_all(covers_dir(&workspace)).unwrap();
    assert_eq!(fake.cover(&workspace, id), said("one"));
    assert_eq!(fake.drawn(), 2);
    let kept = format!("{id}-12-{MTIME}.cover");
    assert_eq!(names(&covers_dir(&workspace)), [kept]);
}

#[test]
fn an_unknown_document_gives_document_not_found() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let known = indexed(&workspace, "a.pdf", "one");
    let unknown = Uuid::from_u128(999);
    assert!(workspace.cover_request(known).is_ok());
    let refused = workspace.cover_request(unknown).err();
    assert!(matches!(refused, Some(Error::DocumentNotFound(id)) if id == unknown));
}

/// Indexes a document of `content` at `name`.
fn indexed_as(workspace: &Workspace, name: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, name, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

fn mark_protected(workspace: &Workspace, id: Uuid) {
    let sql = "UPDATE documents SET protected = 1 WHERE id = ?1";
    assert_eq!(workspace.conn().execute(sql, [id.to_string()]), Ok(1));
}

#[test]
fn documents_that_cannot_have_a_cover_leave_nothing_behind() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let text = indexed_as(&workspace, "a.md", b"# a");
    let invalid = indexed_as(&workspace, "b.pdf", b"cut short");
    let locked = indexed(&workspace, "c.pdf", "locked");
    mark_protected(&workspace, locked);
    let fake = fake();
    let answers = [text, invalid, locked].map(|id| fake.cover(&workspace, id));
    assert_eq!(answers, [None, None, None]);
    assert_eq!(fake.drawn(), 0);
    assert!(!covers_dir(&workspace).exists());
    let good = indexed(&workspace, "d.pdf", "good");
    assert_eq!(fake.cover(&workspace, good), said("good"));
}

#[test]
fn a_document_the_index_has_not_caught_up_with_keeps_no_answer() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    // Replaced on disk, and not indexed yet.
    let path = write_doc(&workspace, "a.pdf", b"%PDF-1.7 three");
    let fake = fake();
    assert_eq!(fake.cover(&workspace, id), None);
    assert_eq!(fake.drawn(), 0);
    assert!(!covers_dir(&workspace).exists());
    workspace.index_file(&path).unwrap();
    assert_eq!(fake.cover(&workspace, id), said("three"));
}

/// Plants at `path` a pipe nobody writes to: opening it may never return.
fn make_pipe(path: &Path) {
    mknodat(CWD, path, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
}

/// The answer of `fake`, failing by time instead of hanging.
fn answer_of(fake: &Fake, workspace: &Workspace, id: Uuid) -> Option<String> {
    let answer = fake.ask(workspace, id);
    answer
        .recv_timeout(FINISHES_WITHIN)
        .expect("an answer in time")
}

#[test]
fn a_planted_entry_that_is_not_a_file_is_not_read() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = indexed(&workspace, "a.pdf", "one");
    let other = indexed(&workspace, "b.pdf", "two");
    let fake = fake();
    assert_eq!(fake.cover(&workspace, other), said("two"));
    let entry = covers_dir(&workspace).join(format!("{id}-12-{MTIME}.cover"));
    make_pipe(&entry);
    assert_eq!(answer_of(&fake, &workspace, id), said("one"));
    assert!(fs::symlink_metadata(&entry).unwrap().file_type().is_fifo());
    // A link to a whole cover, of another document, is not followed either.
    let elsewhere = env.dir("Outside").join("elsewhere.cover");
    let kept = covers_dir(&workspace).join(format!("{other}-12-{MTIME}.cover"));
    fs::copy(kept, &elsewhere).unwrap();
    fs::remove_file(&entry).unwrap();
    symlink(&elsewhere, &entry).unwrap();
    assert_eq!(answer_of(&fake, &workspace, id), said("one"));
    assert_eq!(fs::read_link(&entry).unwrap(), elsewhere);
    assert_eq!(fake.drawn(), 3);
}

/// Indexes a link at `name` leading to `target`.
fn linked(workspace: &Workspace, name: &str, target: &Path) -> Uuid {
    symlink(target, workspace.root().join(name)).unwrap();
    let path = RelativePath::from_bytes(name).unwrap();
    workspace.index_file(&path).unwrap().unwrap().id
}

#[test]
fn a_link_that_leaves_the_workspace_has_no_cover() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let outside = env.dir("Outside").join("private.pdf");
    fs::write(&outside, "%PDF-1.7 private").unwrap();
    let leaving = linked(&workspace, "out.pdf", &outside);
    indexed(&workspace, "a.pdf", "one");
    let staying = linked(&workspace, "in.pdf", &workspace.root().join("a.pdf"));
    let fake = fake();
    assert_eq!(fake.cover(&workspace, leaving), None);
    assert_eq!(fake.drawn(), 0);
    assert!(!covers_dir(&workspace).exists());
    assert_eq!(fake.cover(&workspace, staying), said("one"));
}

#[test]
fn a_planted_mark_counts_as_an_attempt() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let folder = indexed(&workspace, "a.pdf", "one");
    let link = indexed(&workspace, "b.pdf", "two");
    let folder_mark = covers_dir(&workspace).join(format!("{folder}-12-{MTIME}.try1"));
    let link_mark = covers_dir(&workspace).join(format!("{link}-12-{MTIME}.try1"));
    fs::create_dir_all(&folder_mark).unwrap();
    let nowhere = env.dir("Outside").join("nowhere");
    symlink(&nowhere, &link_mark).unwrap();
    for id in [folder, link] {
        assert_eq!(asked(&dying(), &workspace, id), 1);
        let after = fake();
        assert_eq!((after.cover(&workspace, id), after.drawn()), (None, 0));
    }
    assert!(folder_mark.is_dir());
    assert_eq!(fs::read_link(&link_mark).unwrap(), nowhere);
}
