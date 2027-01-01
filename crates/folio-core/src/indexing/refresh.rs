//! Catching up with what changed outside Folio in the folders on screen
//! (spec 05, "Quando a indexação roda").

use std::collections::HashSet;

use uuid::Uuid;

use super::{ReconcileSummary, ScanOptions};
use crate::Result;
use crate::paths::RelativePath;
use crate::workspace::{DirEntry, DirKind, Workspace};

/// A folder on screen, the root for `dir` None.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ShownFolder {
    pub dir: Option<RelativePath>,
    /// The subfolders the tree shows in it; None when there is nothing to
    /// compare: not listed yet, or just read from disk.
    pub folders: Option<Vec<ShownSubfolder>>,
    /// The documents the tree shows in it; None like `folders`.
    pub documents: Option<Vec<Uuid>>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, ts_rs::TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct ShownSubfolder {
    pub path: RelativePath,
    pub other_workspace: bool,
}

/// Only the scan on opening removes leftovers: a conversion may be running.
const KEEP_TEMP_FILES: ScanOptions = ScanOptions {
    remove_temp_files: false,
};

impl Workspace {
    /// Reconciles the root, whose contents always show, and the expanded
    /// folders in `shown`. Returns whether the index changed or a folder has
    /// other subfolders or documents than the ones shown.
    pub fn refresh_folders(&self, shown: &[ShownFolder]) -> Result<bool> {
        let mut summary = ReconcileSummary::default();
        let unlisted_root = shown.iter().all(|folder| folder.dir.is_some());
        let dirs = shown.iter().map(|folder| folder.dir.as_ref());
        for dir in unlisted_root.then_some(None).into_iter().chain(dirs) {
            // A folder that cannot be read is left as the index has it.
            if let Some((found, _)) = self.scan_dir(dir, KEEP_TEMP_FILES)? {
                summary += found;
            }
        }
        let mut changed = summary != ReconcileSummary::default();
        for folder in shown.iter().filter(|folder| !self.skipped(folder)) {
            changed |= self.shows_other_contents(folder)?;
        }
        Ok(changed)
    }

    /// A folder the scan skips is not compared: listing it may lead out of
    /// the workspace. Becoming so shows in the one above.
    fn skipped(&self, shown: &ShownFolder) -> bool {
        let dir = shown.dir.as_ref();
        dir.is_some_and(|dir| self.scan_would_skip(dir))
    }

    /// Whether the folder has other subfolders or documents than `shown`, in
    /// any order. One that cannot be listed has nothing to compare: the tree
    /// could not reload it either.
    fn shows_other_contents(&self, shown: &ShownFolder) -> Result<bool> {
        let dir = shown.dir.as_ref();
        let listed = match self.list_dirs(dir) {
            // Gone, it shows as a difference in the folder above.
            Err(error) if error.is_gone_from_disk() || self.cannot_list(dir, &error) => {
                return Ok(false);
            }
            listed => listed?,
        };
        Ok(other_subfolders(shown, listed) || self.shows_other_documents(shown)?)
    }

    /// Against the index, which may have had a document before this request.
    fn shows_other_documents(&self, shown: &ShownFolder) -> Result<bool> {
        let Some(documents) = &shown.documents else {
            return Ok(false);
        };
        let indexed = self.list_documents(shown.dir.as_ref())?.into_iter();
        let indexed: HashSet<_> = indexed.map(|doc| doc.id).collect();
        Ok(indexed != documents.iter().copied().collect())
    }
}

fn other_subfolders(shown: &ShownFolder, listed: Vec<DirEntry>) -> bool {
    let Some(folders) = &shown.folders else {
        return false;
    };
    let on_disk: HashSet<_> = listed
        .into_iter()
        .map(|entry| (entry.path, entry.kind == DirKind::OtherWorkspace))
        .collect();
    let on_screen = folders.iter().map(|f| (f.path.clone(), f.other_workspace));
    on_disk != on_screen.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::test_docs::write_doc;
    use crate::indexing::reconcile::after_listing;
    use crate::workspace::test_env::TestEnv;

    fn rel(path: &str) -> RelativePath {
        RelativePath::from_bytes(path).unwrap()
    }

    fn all_paths(workspace: &Workspace) -> Vec<String> {
        let docs = workspace.documents_inside(None).unwrap();
        docs.into_iter().map(|doc| doc.path.display()).collect()
    }

    fn unlisted(dir: &str) -> ShownFolder {
        ShownFolder {
            dir: Some(rel(dir)),
            folders: None,
            documents: None,
        }
    }

    #[test]
    fn expanded_folders_pick_up_what_changed_outside() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Solto.md", b"# solto");
        write_doc(&workspace, "Curso/Um.md", b"# um");
        write_doc(&workspace, "Fechada/Dois.md", b"# dois");

        let changed = workspace.refresh_folders(&[unlisted("Curso")]).unwrap();

        assert_eq!(
            (changed, all_paths(&workspace)),
            (true, vec!["Curso/Um.md".into(), "Solto.md".into()])
        );
    }

    fn refreshed(workspace: &Workspace, dirs: &[&str]) -> std::result::Result<bool, String> {
        let dirs: Vec<_> = dirs.iter().map(|dir| unlisted(dir)).collect();
        workspace.refresh_folders(&dirs).map_err(|e| e.to_string())
    }

    #[cfg(unix)]
    fn set_mode(folder: &std::path::Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_left_does_not_stop_the_others() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Sumida/Um.md", b"# um");
        write_doc(&workspace, "Trancada/Dois.md", b"# dois");
        refreshed(&workspace, &["Sumida", "Trancada"]).unwrap();
        std::fs::remove_dir_all(workspace.root().join("Sumida")).unwrap();
        write_doc(&workspace, "Outra/Tres.md", b"# tres");
        let locked = workspace.root().join("Trancada");
        set_mode(&locked, 0o000);
        if std::fs::read_dir(&locked).is_ok() {
            eprintln!("skipped: permissions do not hold for this user (root)");
            return;
        }

        let changed = refreshed(&workspace, &["Sumida", "Trancada", "Outra"]);

        set_mode(&locked, 0o755);
        let kept = vec!["Outra/Tres.md".into(), "Trancada/Dois.md".into()];
        assert_eq!((changed, all_paths(&workspace)), (Ok(true), kept));
    }

    #[test]
    fn folders_without_changes_report_nothing_and_write_nothing() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Solto.md", b"# solto");
        write_doc(&workspace, "Curso/Um.md", b"# um");
        let first = refreshed(&workspace, &["Curso"]);
        let written = workspace.conn().total_changes();

        let second = refreshed(&workspace, &["Curso"]);

        let wrote = workspace.conn().total_changes() - written;
        assert_eq!((first, second, wrote), (Ok(true), Ok(false), 0));
    }

    /// What the tree shows in `dir` ("" for the root): these subfolders.
    fn showing(dir: &str, folders: &[&str]) -> ShownFolder {
        let subfolder = |path: &&str| ShownSubfolder {
            path: rel(path),
            other_workspace: false,
        };
        ShownFolder {
            dir: (!dir.is_empty()).then(|| rel(dir)),
            folders: Some(folders.iter().map(subfolder).collect()),
            documents: None,
        }
    }

    #[test]
    fn a_folder_that_arrived_or_left_counts_as_a_change() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let at = |path: &str| workspace.root().join(path);
        for folder in ["Curso/Aulas", "Curso/Provas", "Fim"] {
            std::fs::create_dir_all(at(folder)).unwrap();
        }
        let shown = [
            showing("", &["Fim", "Curso"]),
            showing("Curso", &["Curso/Provas", "Curso/Aulas"]),
        ];
        let ask = || workspace.refresh_folders(&shown).map_err(|e| e.to_string());

        let same = ask();
        std::fs::create_dir(at("Nova")).unwrap();
        let arrived = ask();
        std::fs::remove_dir(at("Nova")).unwrap();
        std::fs::remove_dir(at("Curso/Provas")).unwrap();
        let left = ask();

        assert_eq!((same, arrived, left), (Ok(false), Ok(true), Ok(true)));
    }

    #[cfg(unix)]
    fn folder_with_a_subfolder(workspace: &Workspace, name: &str) -> std::path::PathBuf {
        write_doc(workspace, &format!("{name}/Um.md"), b"# um");
        let folder = workspace.root().join(name);
        std::fs::create_dir(folder.join("Dentro")).unwrap();
        folder
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_folder_is_not_a_change_every_time() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let locked = folder_with_a_subfolder(&workspace, "Trancada");
        let shown = [
            showing("", &["Trancada"]),
            showing("Trancada", &["Trancada/Dentro"]),
        ];
        let ask = || workspace.refresh_folders(&shown).map_err(|e| e.to_string());
        ask().unwrap();
        set_mode(&locked, 0o000);
        if std::fs::read_dir(&locked).is_ok() {
            eprintln!("skipped: permissions do not hold for this user (root)");
            return;
        }

        let (first, second) = (ask(), ask());

        std::fs::create_dir(workspace.root().join("Nova")).unwrap();
        let control = ask();
        set_mode(&locked, 0o755);
        assert_eq!((first, second, control), (Ok(false), Ok(false), Ok(true)));
    }

    /// Another workspace and a link out of this one, each with a subfolder,
    /// beside an ordinary folder.
    #[cfg(unix)]
    fn folders_the_scan_skips(env: &TestEnv, workspace: &Workspace) {
        write_doc(workspace, "Outro/.folio/folio.db", b"outro workspace");
        write_doc(workspace, "Outro/Dele.md", b"# dele");
        write_doc(workspace, "Outro/Sub/Fundo.md", b"# fundo");
        write_doc(workspace, "Comum/Um.md", b"# um");
        let outside = env.home().join("Fora");
        std::fs::create_dir_all(outside.join("Sub")).unwrap();
        std::fs::write(outside.join("Segredo.md"), b"fora").unwrap();
        std::fs::write(outside.join("Sub/Outro.md"), b"fora").unwrap();
        std::os::unix::fs::symlink(&outside, workspace.root().join("Link")).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn an_expanded_folder_the_scan_skips_is_not_indexed() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        folders_the_scan_skips(&env, &workspace);
        let dirs = ["Outro", "Outro/Sub", "Link", "Link/Sub", "Comum"];

        let expanding = refreshed(&workspace, &dirs);
        let shown = dirs.map(|dir| showing(dir, &[]));
        let coming_back = workspace.refresh_folders(&shown).map_err(|e| e.to_string());

        assert_eq!(
            (expanding, coming_back, all_paths(&workspace)),
            (Ok(true), Ok(false), vec!["Comum/Um.md".into()])
        );
    }

    #[test]
    fn a_folder_that_became_another_workspace_counts_as_a_change() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        std::fs::create_dir(workspace.root().join("Curso")).unwrap();
        let shown = [showing("", &["Curso"])];
        let ask = || workspace.refresh_folders(&shown).map_err(|e| e.to_string());

        let before = ask();
        std::fs::create_dir(workspace.root().join("Curso/.folio")).unwrap();
        let after = ask();

        assert_eq!((before, after), (Ok(false), Ok(true)));
    }

    /// Once `dir` is listed, swaps it for a link to a folder outside that has
    /// a file of the same name.
    #[cfg(unix)]
    fn swap_for_a_link_once_listed(env: &TestEnv, workspace: &Workspace, dir: &str) {
        let outside = env.home().join("Fora");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("Um.md"), b"de fora").unwrap();
        let (dir, folder, away) = (
            rel(dir),
            workspace.root().join(dir),
            env.home().join("Antes"),
        );
        after_listing::set(move |listed| {
            if listed == Some(&dir) {
                std::fs::rename(&folder, &away).unwrap();
                std::os::unix::fs::symlink(&outside, &folder).unwrap();
            }
        });
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_swapped_for_a_link_while_it_is_read_is_not_indexed() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Curso/Um.md", b"# um");
        write_doc(&workspace, "Comum/Um.md", b"# um");
        swap_for_a_link_once_listed(&env, &workspace, "Curso");

        let changed = refreshed(&workspace, &["Curso", "Comum"]);

        after_listing::set(|_| {});
        let indexed = all_paths(&workspace);
        assert_eq!((changed, indexed), (Ok(true), vec!["Comum/Um.md".into()]));
    }

    #[test]
    fn an_expanded_folder_replaced_by_a_file_loses_its_documents() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Curso/Um.md", b"# um");
        refreshed(&workspace, &["Curso"]).unwrap();
        std::fs::remove_dir_all(workspace.root().join("Curso")).unwrap();
        std::fs::write(workspace.root().join("Curso"), b"arquivo").unwrap();

        let changed = refreshed(&workspace, &["Curso"]);

        assert_eq!((changed, all_paths(&workspace)), (Ok(true), vec![]));
    }

    #[test]
    fn a_document_the_tree_does_not_show_counts_as_a_change() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Um.md", b"# um");
        write_doc(&workspace, "Dois.md", b"# dois");
        refreshed(&workspace, &[]).unwrap();
        let documents = workspace.list_documents(None).unwrap();
        let ids: Vec<_> = documents.iter().rev().map(|doc| doc.id).collect();
        let ask = |documents: &[Uuid]| {
            let mut root = showing("", &[]);
            root.documents = Some(documents.to_vec());
            workspace
                .refresh_folders(&[root])
                .map_err(|e| e.to_string())
        };

        let (unshown, reordered) = (ask(&ids[..1]), ask(&ids));

        assert_eq!((unshown, reordered), (Ok(true), Ok(false)));
    }

    #[test]
    fn a_folder_that_left_is_not_a_change_every_time() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        write_doc(&workspace, "Sumida/Um.md", b"# um");
        refreshed(&workspace, &["Sumida"]).unwrap();
        let mut gone = showing("Sumida", &[]);
        gone.documents = Some(vec![workspace.documents_inside(None).unwrap()[0].id]);
        std::fs::remove_dir_all(workspace.root().join("Sumida")).unwrap();
        let shown = [showing("", &[]), gone];
        let ask = || workspace.refresh_folders(&shown).map_err(|e| e.to_string());

        let answers = (ask(), ask(), ask());

        assert_eq!(answers, (Ok(true), Ok(false), Ok(false)));
    }
}
