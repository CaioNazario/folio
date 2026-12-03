//! A document whose name is not UTF-8 is indexed, shows with U+FFFD in place
//! of the invalid bytes, and opens, renames, moves and goes to the trash like
//! any other (spec 02, "Critérios de aceite").
#![cfg(unix)]

use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use folio_core::clock::SystemClock;
use folio_core::db::GlobalDb;
use folio_core::documents::Document;
use folio_core::ids::UuidV7Ids;
use folio_core::indexing::ScanOptions;
use folio_core::integrity::Trash;
use folio_core::paths::RelativePath;
use folio_core::services::Services;
use folio_core::workspace::{FolioDirStore, Workspace};

/// Records what was sent to the trash instead of touching the system one.
#[derive(Default)]
struct RecordingTrash(Mutex<Vec<PathBuf>>);

impl Trash for RecordingTrash {
    fn send(&self, path: &Path) -> Result<(), String> {
        self.0.lock().unwrap().push(path.to_path_buf());
        fs::remove_file(path).map_err(|e| e.to_string())
    }
}

struct Env {
    _home: tempfile::TempDir,
    workspace: Workspace,
}

const NAME: &[u8] = b"relat\xf3rio.txt";

fn env() -> Env {
    let home = tempfile::tempdir().unwrap();
    let (clock, ids) = (Arc::new(SystemClock), Arc::new(UuidV7Ids));
    let trash = Arc::new(RecordingTrash::default());
    let global = GlobalDb::open(&home.path().join("global.db"), clock.clone(), ids.clone());
    let services = Services {
        home: home.path().to_path_buf(),
        global: global.unwrap(),
        store: Box::new(FolioDirStore),
        clock,
        ids,
        trash,
    };
    let root = workspace_root(home.path());
    let workspace = Workspace::open(&root, &services).unwrap();
    Env {
        _home: home,
        workspace,
    }
}

/// A workspace with the non-UTF-8 document at the root and an empty folder.
fn workspace_root(home: &Path) -> PathBuf {
    let root = home.join("Folio");
    fs::create_dir_all(root.join("Antigos")).unwrap();
    fs::write(root.join(OsStr::from_bytes(NAME)), "Texto do relatório").unwrap();
    root
}

fn scanned(env: &Env) -> Document {
    let options = ScanOptions {
        remove_temp_files: false,
    };
    env.workspace.full_scan(options, &mut |_| {}).unwrap();
    let docs = env.workspace.list_documents(None).unwrap();
    assert_eq!(docs.len(), 1);
    docs.into_iter().next().unwrap()
}

#[test]
fn non_utf8_name_is_indexed_and_shown_with_replacement_character() {
    let env = env();
    let doc = scanned(&env);
    assert_eq!(doc.name, "relat\u{FFFD}rio.txt");
    assert_eq!(doc.path.as_bytes(), NAME);
    assert!(doc.valid);
}

#[test]
fn non_utf8_name_opens() {
    let env = env();
    let doc = scanned(&env);
    let view = env.workspace.document_view(doc.id).unwrap();
    assert_eq!(view.document.id, doc.id);
    let content = env.workspace.text_content(doc.id).unwrap();
    assert_eq!(content.text, "Texto do relatório");
}

#[test]
fn non_utf8_name_renames() {
    let env = env();
    let doc = scanned(&env);
    let renamed = env.workspace.rename_document(doc.id, "Relatório").unwrap();
    assert_eq!(renamed.name, "Relatório.txt");
    assert!(env.workspace.root().join("Relatório.txt").is_file());
    assert!(!env.workspace.root().join(OsStr::from_bytes(NAME)).exists());
}

#[test]
fn non_utf8_name_moves_keeping_its_bytes() {
    let env = env();
    let doc = scanned(&env);
    let folder = RelativePath::from_bytes(b"Antigos".to_vec()).unwrap();
    let moved = env.workspace.move_document(doc.id, Some(&folder)).unwrap();
    assert_eq!(moved.path.as_bytes(), b"Antigos/relat\xf3rio.txt");
    assert!(moved.path.resolve(env.workspace.root()).is_file());
}

#[test]
fn non_utf8_name_goes_to_the_trash() {
    let env = env();
    let doc = scanned(&env);
    env.workspace.trash_document(doc.id).unwrap();
    let item = std::fs::read_dir(env.workspace.root().join(".folio/trash"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert!(item.path().join(OsStr::from_bytes(NAME)).is_file());
    assert!(!env.workspace.root().join(OsStr::from_bytes(NAME)).exists());
    assert!(env.workspace.list_documents(None).unwrap().is_empty());
}
