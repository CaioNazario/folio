//! Importing documents from anywhere on the disk, by the file picker or by
//! drag-and-drop (spec 09, "Importação").

use std::ffi::OsStr;
use std::fs::File;
use std::path::{Path, PathBuf};

use super::destination::record_last_destination;
use crate::Result;
use crate::documents::Document;
use crate::documents::index::document_format;
use crate::integrity::publish_new_file;
use crate::paths::{RelativePath, os_bytes};
use crate::workspace::Workspace;

/// What an import did, for the toast and the tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ImportReport {
    /// The documents copied (or moved from the inbox), with new ids.
    pub imported: Vec<Document>,
    /// How many files were not documents, left where they were.
    pub skipped: u32,
    /// Files the app that owns them did not let the Folio read (Android).
    /// The core imports from paths and never counts one; the `src-tauri`
    /// adds the sources it could not stage.
    pub unreadable: u32,
    /// Files already in the workspace, not copied: the UI selects them.
    pub already_in_workspace: Vec<RelativePath>,
}

/// What happened to one file of an import.
enum Outcome {
    Imported(Document),
    Skipped,
    AlreadyInWorkspace(RelativePath),
}

impl ImportReport {
    fn add(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Imported(doc) => self.imported.push(doc),
            Outcome::Skipped => self.skipped += 1,
            Outcome::AlreadyInWorkspace(path) => self.already_in_workspace.push(path),
        }
    }
}

impl Workspace {
    /// Imports the files `sources` into the project or folder `dest`. A file
    /// of the inbox folder `inbox` is moved instead of copied.
    pub fn import_documents(
        &self,
        sources: &[PathBuf],
        dest: &RelativePath,
        inbox: &Path,
    ) -> Result<ImportReport> {
        let dest_dir = self.checked_dir(Some(dest))?;
        let mut report = ImportReport::default();
        for source in sources {
            report.add(self.import_one(source, dest, &dest_dir, inbox)?);
        }
        if !report.imported.is_empty() {
            self.update_index_after_disk(|conn| record_last_destination(conn, dest));
        }
        Ok(report)
    }

    /// One file: a document already in the workspace stays where it is, one
    /// of the inbox is moved (no two versions of it), any other is copied.
    fn import_one(
        &self,
        source: &Path,
        dest: &RelativePath,
        dest_dir: &Path,
        inbox: &Path,
    ) -> Result<Outcome> {
        let name = source.file_name().unwrap_or_default();
        if document_format(name).is_none() {
            return Ok(Outcome::Skipped);
        }
        if let Ok(inside) = RelativePath::from_absolute(self.root(), source) {
            return Ok(Outcome::AlreadyInWorkspace(inside));
        }
        if source.parent() == Some(inbox) {
            let moved = self.move_from_inbox(inbox, os_bytes::as_bytes(name), dest)?;
            return Ok(Outcome::Imported(moved));
        }
        let copied = self.copy_in(source, name, dest_dir)?;
        Ok(Outcome::Imported(self.index_arrived(&copied)?))
    }

    /// Copies `source` into `dest_dir` as `name`, through a temp file and
    /// without overwriting (spec 01, guarantee 2). Returns the new path.
    pub(super) fn copy_in(&self, source: &Path, name: &OsStr, dest_dir: &Path) -> Result<PathBuf> {
        publish_new_file(self.tmp_dir(), dest_dir, name, |file| {
            std::io::copy(&mut File::open(source)?, file).map(drop)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::workspace::test_env::TestEnv;

    /// A workspace with the project `Faculdade`, an inbox folder and a
    /// pendrive to import from.
    struct Setup {
        _env: TestEnv,
        workspace: Workspace,
        inbox: PathBuf,
        pendrive: PathBuf,
        dest: RelativePath,
    }

    fn setup() -> Setup {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        fs::create_dir(workspace.root().join("Faculdade")).unwrap();
        let inbox = env.dir("Downloads");
        let pendrive = env.dir("Pendrive");
        let dest = RelativePath::from_bytes("Faculdade").unwrap();
        Setup {
            _env: env,
            workspace,
            inbox,
            pendrive,
            dest,
        }
    }

    impl Setup {
        /// Imports `sources` into `Faculdade`.
        fn import(&self, sources: &[PathBuf]) -> ImportReport {
            self.workspace
                .import_documents(sources, &self.dest, &self.inbox)
                .unwrap()
        }
    }

    #[test]
    fn import_copies_document_and_keeps_source_intact() {
        let s = setup();
        let source = s.pendrive.join("Aula.txt");
        fs::write(&source, "aula").unwrap();

        s.import(std::slice::from_ref(&source));

        let copied = s.workspace.root().join("Faculdade/Aula.txt");
        assert_eq!(fs::read_to_string(copied).unwrap(), "aula");
        assert_eq!(fs::read_to_string(source).unwrap(), "aula");
    }

    #[test]
    fn import_indexes_copied_documents_with_new_ids() {
        let s = setup();
        let sources = [s.pendrive.join("Aula.txt"), s.pendrive.join("Notas.md")];
        for source in &sources {
            fs::write(source, "texto").unwrap();
        }

        let report = s.import(&sources);

        let paths: Vec<_> = report.imported.iter().map(|doc| doc.path.clone()).collect();
        let expected = ["Faculdade/Aula.txt", "Faculdade/Notas.md"]
            .map(|p| RelativePath::from_bytes(p).unwrap());
        assert_eq!(paths, expected);
        for doc in &report.imported {
            assert_eq!(&s.workspace.document(doc.id).unwrap(), doc);
        }
    }

    #[test]
    fn import_adds_suffix_on_collision() {
        let s = setup();
        fs::write(s.workspace.root().join("Faculdade/Aula.txt"), "antiga").unwrap();
        let source = s.pendrive.join("Aula.txt");
        fs::write(&source, "nova").unwrap();

        let report = s.import(std::slice::from_ref(&source));

        assert_eq!(report.imported[0].name, "Aula (1).txt");
        let kept = s.workspace.root().join("Faculdade/Aula.txt");
        assert_eq!(fs::read_to_string(kept).unwrap(), "antiga");
    }

    #[test]
    fn import_skips_non_documents_and_counts_them() {
        let s = setup();
        let sources = ["foto.gif", "Aula.txt", "setup.zip"].map(|name| s.pendrive.join(name));
        for source in &sources {
            fs::write(source, "x").unwrap();
        }

        let report = s.import(&sources);

        assert_eq!((report.imported.len(), report.skipped), (1, 2));
        assert!(!s.workspace.root().join("Faculdade/foto.gif").exists());
    }

    #[test]
    fn import_report_counts_no_unreadable_files_of_its_own() {
        let s = setup();
        let sources = ["foto.gif", "Aula.txt"].map(|name| s.pendrive.join(name));
        for source in &sources {
            fs::write(source, "x").unwrap();
        }

        let report = s.import(&sources);

        assert_eq!(
            (report.imported.len(), report.skipped, report.unreadable),
            (1, 1, 0)
        );
    }

    #[test]
    fn import_refuses_dest_that_is_a_symlink_outside_workspace() {
        let s = setup();
        let outside = s._env.dir("Outside");
        std::os::unix::fs::symlink(&outside, s.workspace.root().join("Link")).unwrap();
        let source = s.pendrive.join("Aula.txt");
        fs::write(&source, "aula").unwrap();
        let link = RelativePath::from_bytes("Link").unwrap();

        let result = s.workspace.import_documents(&[source], &link, &s.inbox);

        assert!(matches!(result, Err(crate::Error::OutsideWorkspace)));
        assert_eq!(fs::read_dir(outside).unwrap().count(), 0);
    }

    #[test]
    fn import_does_not_copy_file_already_in_workspace() {
        let s = setup();
        fs::create_dir(s.workspace.root().join("Notas")).unwrap();
        let inside = s.workspace.root().join("Notas/Aula.txt");
        fs::write(&inside, "aula").unwrap();

        let report = s.import(std::slice::from_ref(&inside));

        let aula = RelativePath::from_bytes("Notas/Aula.txt").unwrap();
        assert_eq!(report.already_in_workspace, [aula]);
        assert!(!s.workspace.root().join("Faculdade/Aula.txt").exists());
    }

    #[test]
    fn import_moves_file_from_inbox_instead_of_copying() {
        let s = setup();
        let downloaded = s.inbox.join("Edital.txt");
        fs::write(&downloaded, "edital").unwrap();

        let report = s.import(std::slice::from_ref(&downloaded));

        assert_eq!(report.imported[0].name, "Edital.txt");
        let moved = s.workspace.root().join("Faculdade/Edital.txt");
        assert_eq!(fs::read_to_string(moved).unwrap(), "edital");
        assert!(!downloaded.exists());
    }

    #[test]
    fn import_records_last_destination() {
        let s = setup();
        let source = s.pendrive.join("Aula.txt");
        fs::write(&source, "aula").unwrap();

        s.import(std::slice::from_ref(&source));

        assert_eq!(s.workspace.last_destination().unwrap(), Some(s.dest));
    }

    #[test]
    fn import_keeps_last_destination_when_nothing_was_imported() {
        let s = setup();
        fs::create_dir(s.workspace.root().join("Notas")).unwrap();
        let notas = RelativePath::from_bytes("Notas").unwrap();
        let [aula, foto] = ["Aula.txt", "foto.gif"].map(|name| s.pendrive.join(name));
        for source in [&aula, &foto] {
            fs::write(source, "x").unwrap();
        }
        s.import(&[aula]);

        s.workspace
            .import_documents(&[foto], &notas, &s.inbox)
            .unwrap();

        assert_eq!(s.workspace.last_destination().unwrap(), Some(s.dest));
    }
}
