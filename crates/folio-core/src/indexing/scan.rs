//! The full scan: reconciling every directory of the workspace, from the root
//! down (spec 05, "Escaneamento completo").

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use super::ReconcileSummary;
use super::disk::file_paths;
use crate::Error;
use crate::Result;
use crate::integrity::is_hidden_temp_name;
use crate::paths::{RelativePath, os_bytes};
use crate::workspace::{DirKind, Workspace};

/// How a full scan behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanOptions {
    /// Remove leftover `.folio-tmp-*` files. Only the scan on opening does it:
    /// then no conversion is running.
    pub remove_temp_files: bool,
}

/// Running totals, reported after each directory.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ScanProgress {
    pub dirs: u64,
    pub documents: u64,
}

impl Workspace {
    /// Reconciles the whole workspace. Blocking: the app runs it on its own
    /// thread, and `progress` receives the totals after each directory.
    pub fn full_scan(
        &self,
        options: ScanOptions,
        progress: &mut dyn FnMut(ScanProgress),
    ) -> Result<ReconcileSummary> {
        let (mut summary, mut totals) = (ReconcileSummary::default(), ScanProgress::default());
        let (mut pending, mut visited) = (vec![None], HashSet::new());
        while let Some(dir) = pending.pop() {
            let Some((dir_summary, seen)) = self.scan_dir(dir.as_ref(), options)? else {
                continue;
            };
            summary += dir_summary;
            totals.dirs += 1;
            totals.documents += seen;
            progress(totals);
            // A folder gone since its reconciliation was not walked after all.
            let Some(folders) = self.folders_in(dir.as_ref())? else {
                continue;
            };
            pending.extend(folders.into_iter().map(Some));
            visited.insert(dir);
        }
        summary.missing += self.mark_unvisited_missing(None, &visited)?;
        self.remove_orphan_dirs()?;
        self.remove_stale_covers();
        Ok(summary)
    }

    /// `None` for a folder the user cannot read: it is left as the index has
    /// it (spec 05). An unreadable root ends the scan.
    pub(crate) fn scan_dir(
        &self,
        dir: Option<&RelativePath>,
        options: ScanOptions,
    ) -> Result<Option<(ReconcileSummary, u64)>> {
        match self.clean_and_reconcile(dir, options) {
            Err(error) if dir.is_some_and(|dir| self.listing_failed(dir, &error)) => {
                log::warn!("skipping a folder that cannot be read: {error}");
                Ok(None)
            }
            done => done.map(Some),
        }
    }

    fn clean_and_reconcile(
        &self,
        dir: Option<&RelativePath>,
        options: ScanOptions,
    ) -> Result<(ReconcileSummary, u64)> {
        if options.remove_temp_files {
            self.remove_temp_files(dir)?;
        }
        self.reconcile(dir)
    }

    /// Subdirectories to walk into. Another workspace inside this one shows
    /// as a blocked folder and is never entered (spec 03). `None` for a folder
    /// that left the disk since it was listed. One that stopped being readable
    /// since then has its subfolders left alone.
    pub(crate) fn folders_in(
        &self,
        dir: Option<&RelativePath>,
    ) -> Result<Option<Vec<RelativePath>>> {
        let children = match self.list_dirs(dir) {
            Err(error) if error.is_gone_from_disk() => return Ok(None),
            Err(error) if self.cannot_list(dir, &error) => {
                log::warn!("skipping the folders of one that cannot be read: {error}");
                return Ok(Some(Vec::new()));
            }
            listed => listed?,
        };
        let children = children.into_iter();
        let folders = children.filter(|child| child.kind == DirKind::Folder);
        Ok(Some(folders.map(|child| child.path).collect()))
    }

    /// Whether `error`, from listing `dir`, says only that it cannot be read.
    pub(super) fn cannot_list(&self, dir: Option<&RelativePath>, error: &Error) -> bool {
        error.is_permission_denied() || dir.is_some_and(|dir| self.listing_failed(dir, error))
    }

    /// Deletes the `.folio-tmp-*` files directly in `dir`. They are Folio's
    /// own leftovers (spec 01), never user files.
    fn remove_temp_files(&self, dir: Option<&RelativePath>) -> Result<()> {
        for path in file_paths(self.root(), dir)? {
            let name = os_bytes::as_bytes(path.file_name());
            if !is_hidden_temp_name(name) {
                continue;
            }
            remove_leftover(&path.resolve(self.root()));
        }
        Ok(())
    }
}

/// A leftover that cannot be removed (read-only folder or disk) stays for the
/// next opening: it never holds the scan back. One already gone is removed.
fn remove_leftover(full: &Path) {
    match fs::remove_file(full) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => {
            log::warn!("removing a leftover temporary file failed: {e}");
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::Format;
    use crate::documents::test_docs::write_doc;
    use crate::workspace::test_env::TestEnv;

    const OPENING: ScanOptions = ScanOptions {
        remove_temp_files: true,
    };

    fn scan(workspace: &Workspace) -> ReconcileSummary {
        workspace.full_scan(OPENING, &mut |_| {}).unwrap()
    }

    fn write_all(workspace: &Workspace, paths: &[&str]) {
        for path in paths {
            write_doc(workspace, path, b"texto");
        }
    }

    fn all_paths(workspace: &Workspace) -> Vec<String> {
        let docs = workspace.documents_inside(None).unwrap();
        docs.into_iter().map(|doc| doc.path.display()).collect()
    }

    #[test]
    fn full_scan_indexes_whole_tree() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        for path in [
            "leia-me.txt",
            "Faculdade/TCC/Trabalho.pdf",
            "Trabalho/Contrato.md",
        ] {
            write_doc(&workspace, path, b"texto");
        }

        let summary = scan(&workspace);

        assert_eq!(summary.added, 3);
        let expected = [
            "Faculdade/TCC/Trabalho.pdf",
            "Trabalho/Contrato.md",
            "leia-me.txt",
        ];
        assert_eq!(all_paths(&workspace), expected);
    }

    #[test]
    fn full_scan_skips_hidden_dirs_symlinked_dirs_and_nested_workspaces() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, ".git/notas.md", b"oculto");
        write_doc(&workspace, "Copiado/.folio/folio.db", b"outro workspace");
        write_doc(&workspace, "Copiado/Dele.md", b"de outro workspace");
        let outside = env.dir("Fora");
        std::fs::write(outside.join("Fora.md"), b"fora").unwrap();
        std::os::unix::fs::symlink(&outside, workspace.root().join("Atalho")).unwrap();
        write_doc(&workspace, "Faculdade/Meu.md", b"meu");

        scan(&workspace);

        assert_eq!(all_paths(&workspace), ["Faculdade/Meu.md"]);
    }

    #[test]
    fn scan_does_not_index_file_symlink_pointing_outside_workspace() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let secret = env.dir("Fora").join("segredo.txt");
        std::fs::write(&secret, b"segredo").unwrap();
        std::os::unix::fs::symlink(&secret, workspace.root().join("notas.txt")).unwrap();
        write_doc(&workspace, "Meu.md", b"meu");

        scan(&workspace);

        assert_eq!(all_paths(&workspace), ["Meu.md"]);
    }

    #[test]
    fn broken_file_symlink_is_hidden() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let gone = env.home().join("Fora/sumiu.txt");
        std::os::unix::fs::symlink(&gone, workspace.root().join("quebrado.txt")).unwrap();
        write_doc(&workspace, "Meu.md", b"meu");

        scan(&workspace);

        assert_eq!(all_paths(&workspace), ["Meu.md"]);
    }

    #[test]
    fn scan_indexes_file_symlink_pointing_inside_workspace() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Contas/Boleto.txt", b"boleto");
        let target = workspace.root().join("Contas/Boleto.txt");
        std::os::unix::fs::symlink(target, workspace.root().join("Atalho.txt")).unwrap();

        scan(&workspace);

        assert_eq!(all_paths(&workspace), ["Atalho.txt", "Contas/Boleto.txt"]);
    }

    #[test]
    fn scan_hides_indexed_symlink_that_now_points_outside_workspace() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Contas/Boleto.txt", b"boleto");
        let link = workspace.root().join("Atalho.txt");
        std::os::unix::fs::symlink(workspace.root().join("Contas/Boleto.txt"), &link).unwrap();
        scan(&workspace);
        let secret = env.dir("Fora").join("segredo.txt");
        std::fs::write(&secret, b"segredo").unwrap();
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&secret, &link).unwrap();

        scan(&workspace);

        assert_eq!(all_paths(&workspace), ["Contas/Boleto.txt"]);
    }

    #[test]
    fn full_scan_removes_leftover_hidden_temp_files_when_opening() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let temp = "Faculdade/.folio-tmp-a1b2c3";
        let user = "Faculdade/.oculto-do-usuario";
        write_all(&workspace, &[temp, user]);

        scan(&workspace);

        let exists = |path: &str| workspace.root().join(path).exists();
        assert_eq!((exists(temp), exists(user)), (false, true));
    }

    #[test]
    fn full_scan_keeps_user_files_that_only_share_the_temp_prefix() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let names = [
            "Faculdade/.folio-tmp-notes.txt",
            "Faculdade/.folio-tmp-a1b2c3d",
            "Faculdade/.folio-tmp-",
        ];
        write_all(&workspace, &names);

        scan(&workspace);

        let exists = |path: &str| workspace.root().join(path).exists();
        assert_eq!(names.map(exists), [true, true, true]);
    }

    #[test]
    fn full_scan_keeps_temp_files_when_not_opening() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(
            &workspace,
            "Faculdade/.folio-tmp-a1b2c3",
            b"conversao em andamento",
        );
        let later = ScanOptions {
            remove_temp_files: false,
        };

        workspace.full_scan(later, &mut |_| {}).unwrap();

        assert!(
            workspace
                .root()
                .join("Faculdade/.folio-tmp-a1b2c3")
                .exists()
        );
    }

    #[test]
    fn full_scan_removes_orphan_icons() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        env.dir("Folio/Faculdade");
        env.dir("Folio/Trabalho");
        for name in ["Faculdade", "Trabalho"] {
            let path = RelativePath::from_bytes(name).unwrap();
            workspace.set_icon(&path, Some("folder")).unwrap();
        }
        std::fs::remove_dir(workspace.root().join("Trabalho")).unwrap();

        scan(&workspace);

        let count: i64 = workspace
            .conn()
            .query_row("SELECT count(*) FROM icons", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn full_scan_reports_progress() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_all(
            &workspace,
            &[
                "a.md",
                "Faculdade/b.md",
                "Faculdade/TCC/c.md",
                "Faculdade/TCC/d.md",
            ],
        );
        let mut reports = Vec::new();

        workspace
            .full_scan(OPENING, &mut |progress| reports.push(progress))
            .unwrap();

        let last = ScanProgress {
            dirs: 3,
            documents: 4,
        };
        assert_eq!((reports.len(), reports.last()), (3, Some(&last)));
    }

    #[test]
    fn full_scan_marks_documents_of_vanished_dir_missing() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Faculdade/TCC/Trabalho.pdf", b"%PDF-1.7\n");
        write_doc(&workspace, "Trabalho/Contrato.md", b"# contrato");
        scan(&workspace);
        std::fs::remove_dir_all(workspace.root().join("Faculdade")).unwrap();

        let summary = scan(&workspace);

        assert_eq!(summary.missing, 1);
        assert_eq!(all_paths(&workspace), ["Trabalho/Contrato.md"]);
    }

    #[test]
    fn deleting_database_and_reopening_reindexes_everything() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        for path in [
            "leia-me.txt",
            "Faculdade/TCC/Trabalho.pdf",
            "Trabalho/Contrato.md",
        ] {
            write_doc(&workspace, path, b"texto");
        }
        scan(&workspace);
        let folio = workspace.root().join(".folio");
        drop(workspace);
        for name in ["folio.db", "folio.db-wal", "folio.db-shm"] {
            let _ = std::fs::remove_file(folio.join(name));
        }

        let reopened = env.open_workspace();
        let summary = scan(&reopened);

        assert_eq!(summary.added, 3);
        assert_eq!(all_paths(&reopened).len(), 3);
    }

    #[test]
    fn full_scan_indexes_csv_jpeg_and_png_by_signature() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let files: [(&str, &[u8]); 4] = [
            ("Dados.tsv", b"a\tb\n"),
            ("Foto.JPG", b"\xff\xd8\xff\xe0"),
            ("Logo.png", b"\x89PNG\r\n\x1a\n"),
            ("Falsa.png", b"texto"),
        ];
        for (name, content) in files {
            write_doc(&workspace, name, content);
        }

        scan(&workspace);

        let found = workspace.documents_inside(None).unwrap();
        let found = found.iter().map(|d| (d.format, d.valid));
        let expected = [(Format::Csv, true), (Format::Png, false)];
        assert_eq!(found.clone().take(2).collect::<Vec<_>>(), expected);
        assert_eq!(
            found.skip(2).collect::<Vec<_>>(),
            [(Format::Jpeg, true), (Format::Png, true)]
        );
    }
}
