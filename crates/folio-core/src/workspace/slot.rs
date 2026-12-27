//! The workspace open in this process (spec 03, "Ao iniciar o app"). Opening
//! the one already open reuses it: its lock belongs to this process, so only
//! another process gets `WorkspaceInUse`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use super::validate::FOLIO_DIR;
use super::{Workspace, validate_name};
use crate::services::Services;
use crate::{Error, Result};

/// Holds the open workspace, one per window.
#[derive(Default)]
pub struct WorkspaceSlot {
    current: RwLock<Option<Arc<Workspace>>>,
    /// Directories the user picked, or the core offered, to open as a
    /// workspace (spec 03, "Primeira execução").
    pub(super) chosen: Mutex<Vec<PathBuf>>,
}

/// The result of opening through the slot.
pub struct Opened {
    pub workspace: Arc<Workspace>,
    /// `false` when it was already open and was reused: nothing to index.
    pub fresh: bool,
}

impl WorkspaceSlot {
    /// The open workspace, if any.
    pub fn current(&self) -> Option<Arc<Workspace>> {
        let current = self.current.read().unwrap_or_else(PoisonError::into_inner);
        current.clone()
    }

    /// Opens the last workspace, or reuses it when it is the one already
    /// open; `None` on the first run.
    pub fn open_last(&self, services: &Services) -> Result<Option<Opened>> {
        let Some(root) = Workspace::last_root(services)? else {
            return Ok(None);
        };
        self.open(&root, services).map(Some)
    }

    /// Android (spec 03, "Workspace no Android"): opens `default` when it is
    /// already a workspace; `None` when the UI should offer to create it.
    pub fn open_default(&self, default: &Path, services: &Services) -> Result<Option<Opened>> {
        if !default.join(FOLIO_DIR).is_dir() {
            return Ok(None);
        }
        self.open(default, services).map(Some)
    }

    /// Creates the directory `root` when needed and opens it: the
    /// confirmation of the first-run dialog. A root without projects gets
    /// `default_project`, named by the UI in its language (spec 03).
    pub fn create(
        &self,
        root: &Path,
        services: &Services,
        default_project: &str,
    ) -> Result<Opened> {
        let name = validate_name(default_project)?;
        fs::create_dir_all(root).map_err(|e| Error::io(root, e))?;
        let opened = self.open(root, services)?;
        add_default_project(&opened.workspace, &name)?;
        Ok(opened)
    }

    /// Opens `root`, or reuses it when it is the one already open.
    pub fn open(&self, root: &Path, services: &Services) -> Result<Opened> {
        // Held while opening: two calls at once (StrictMode, a reload) must
        // not both try to take the lock.
        let mut current = self.current.write().unwrap_or_else(PoisonError::into_inner);
        if let Some(open) = current.as_ref().filter(|open| open.root() == root) {
            return Ok(Opened {
                workspace: open.clone(),
                fresh: false,
            });
        }
        // Switching closes the open one (database and lock) before opening
        // the other (spec 03, "Trocar de workspace").
        if let Some(replaced) = current.take() {
            replaced.passes.stop();
        }
        let workspace = Arc::new(Workspace::open(root, services)?);
        *current = Some(workspace.clone());
        Ok(Opened {
            workspace,
            fresh: true,
        })
    }
}

/// Creates the project `name` when the root has none. A file already
/// called `name` is left alone: the workspace just opens without it.
fn add_default_project(workspace: &Workspace, name: &str) -> Result<()> {
    if !workspace.list_dirs(None)?.is_empty() {
        return Ok(());
    }
    match workspace.create_project(name) {
        Err(Error::AlreadyExists(_)) => Ok(()),
        created => created.map(drop),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::test_env::TestEnv;

    #[test]
    fn opening_same_root_again_reuses_the_open_workspace() {
        let env = TestEnv::new();
        let root = env.dir("Folio");
        let slot = WorkspaceSlot::default();
        let first = slot.open(&root, &env.services).unwrap();

        let again = slot.open(&root, &env.services).unwrap();

        assert!(Arc::ptr_eq(&first.workspace, &again.workspace));
        assert_eq!((first.fresh, again.fresh), (true, false));
    }

    #[test]
    fn opening_last_workspace_again_reuses_the_open_workspace() {
        let env = TestEnv::new();
        let slot = WorkspaceSlot::default();
        let first = slot.open(&env.dir("Folio"), &env.services).unwrap();

        let again = slot.open_last(&env.services).unwrap().unwrap();

        assert!(Arc::ptr_eq(&first.workspace, &again.workspace));
        assert!(!again.fresh);
    }

    #[test]
    fn opening_other_root_replaces_the_open_workspace_and_releases_its_lock() {
        let env = TestEnv::new();
        let (first, second) = (env.dir("Primeiro"), env.dir("Segundo"));
        let slot = WorkspaceSlot::default();
        drop(slot.open(&first, &env.services).unwrap());

        slot.open(&second, &env.services).unwrap();

        assert_eq!(slot.current().unwrap().root(), second);
        let reopened = Workspace::open(&first, &env.services).unwrap();
        assert_eq!(reopened.root(), first);
    }

    #[test]
    fn opening_root_locked_by_another_instance_still_fails_with_workspace_in_use() {
        let env = TestEnv::new();
        let root = env.dir("Folio");
        let _elsewhere = Workspace::open(&root, &env.services).unwrap();
        let slot = WorkspaceSlot::default();

        let opened = slot.open(&root, &env.services);

        assert!(matches!(opened, Err(Error::WorkspaceInUse)));
    }

    #[test]
    fn creating_root_makes_it_the_open_workspace() {
        let env = TestEnv::new();
        let root = env.services.home.join("Documentos/Folio");
        let slot = WorkspaceSlot::default();

        let created = slot.create(&root, &env.services, "Geral").unwrap();

        assert!(root.is_dir());
        assert!(Arc::ptr_eq(&created.workspace, &slot.current().unwrap()));
    }

    #[test]
    fn switching_root_releases_the_open_workspace_before_opening_the_other() {
        let env = TestEnv::new();
        let first = env.dir("Primeiro");
        let slot = WorkspaceSlot::default();
        drop(slot.open(&first, &env.services).unwrap());

        let missing = slot.open(&env.home().join("Sumiu"), &env.services);

        assert!(matches!(missing, Err(Error::WorkspaceNotFound(_))));
        assert!(slot.current().is_none());
        let reopened = Workspace::open(&first, &env.services).unwrap();
        assert_eq!(reopened.root(), first);
    }

    fn project_names(workspace: &Workspace) -> Vec<String> {
        let dirs = workspace.list_dirs(None).unwrap();
        dirs.iter().map(|dir| dir.path.display()).collect()
    }

    #[test]
    fn create_workspace_creates_default_project_in_empty_root() {
        let env = TestEnv::new();
        let root = env.home().join("Folio");
        let slot = WorkspaceSlot::default();

        let created = slot.create(&root, &env.services, "Geral").unwrap();

        assert_eq!(project_names(&created.workspace), ["Geral"]);
    }

    #[test]
    fn create_workspace_skips_default_project_when_root_has_folders() {
        let env = TestEnv::new();
        let root = env.dir("Folio");
        env.dir("Folio/Trabalho");
        let slot = WorkspaceSlot::default();

        let created = slot.create(&root, &env.services, "Geral").unwrap();

        assert_eq!(project_names(&created.workspace), ["Trabalho"]);
    }

    #[test]
    fn open_workspace_never_creates_default_project() {
        let env = TestEnv::new();
        let slot = WorkspaceSlot::default();

        let opened = slot.open(&env.dir("Folio"), &env.services).unwrap();

        assert!(project_names(&opened.workspace).is_empty());
    }

    #[test]
    fn create_workspace_refuses_invalid_default_project_name_before_touching_disk() {
        let env = TestEnv::new();
        let root = env.home().join("Folio");
        let slot = WorkspaceSlot::default();

        let result = slot.create(&root, &env.services, "a/b");

        assert!(matches!(result, Err(Error::InvalidName(_))));
        assert!(!root.exists());
    }

    #[test]
    fn create_workspace_skips_default_project_when_a_file_has_the_name() {
        let env = TestEnv::new();
        let root = env.dir("Folio");
        std::fs::write(root.join("Geral"), b"meu arquivo").unwrap();
        let slot = WorkspaceSlot::default();

        let created = slot.create(&root, &env.services, "Geral").unwrap();

        assert!(project_names(&created.workspace).is_empty());
        assert_eq!(std::fs::read(root.join("Geral")).unwrap(), b"meu arquivo");
    }

    #[test]
    fn open_default_opens_the_default_dir_when_it_is_a_workspace() {
        let env = TestEnv::new();
        let root = env.dir("Folio");
        drop(Workspace::open(&root, &env.services).unwrap());
        let slot = WorkspaceSlot::default();

        let opened = slot.open_default(&root, &env.services).unwrap();

        assert_eq!(opened.map(|o| o.workspace.root().to_path_buf()), Some(root));
    }

    #[test]
    fn open_default_returns_none_when_the_default_dir_is_not_a_workspace() {
        let env = TestEnv::new();
        let root = env.dir("Folio");
        let slot = WorkspaceSlot::default();

        let opened = slot.open_default(&root, &env.services).unwrap();

        assert!(opened.is_none());
        assert!(!root.join(".folio").exists());
    }
}
