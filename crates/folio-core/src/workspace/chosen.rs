//! Which paths may become a workspace (spec 03, "Primeira execução"): the
//! backend only opens what the user chose, never a path the WebView made up.

use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use super::slot::{Opened, WorkspaceSlot};
use crate::paths::Location;
use crate::services::Services;
use crate::{Error, Result};

impl WorkspaceSlot {
    /// Opens `path` if it is one the user chose (see `authorize`).
    pub fn open_chosen(
        &self,
        path: &Path,
        default_dir: &Path,
        services: &Services,
    ) -> Result<Opened> {
        self.authorize(path, default_dir, services)?;
        self.open(path, services)
            .inspect_err(|error| self.offer_ancestor(error))
    }

    /// Creates and opens `path` if it is one the user chose (see
    /// `authorize`); nothing is created otherwise.
    pub fn create_chosen(
        &self,
        path: &Path,
        default_dir: &Path,
        default_project: &str,
        services: &Services,
    ) -> Result<Opened> {
        self.authorize(path, default_dir, services)?;
        self.create(path, services, default_project)
            .inspect_err(|error| self.offer_ancestor(error))
    }

    /// Whether `path` may become a workspace: fails with `PathNotChosen`.
    fn authorize(&self, path: &Path, default_dir: &Path, services: &Services) -> Result<()> {
        if path == default_dir || self.was_picked(path) || is_registered(path, services)? {
            return Ok(());
        }
        Err(Error::PathNotChosen(path.to_path_buf()))
    }

    /// A nested workspace offers the one it is inside of (the UI shows "open
    /// that one"): that ancestor may be opened next.
    fn offer_ancestor(&self, error: &Error) {
        let Error::NestedWorkspace { ancestor } = error else {
            return;
        };
        let mut chosen = self.chosen.lock().unwrap_or_else(PoisonError::into_inner);
        chosen.push(ancestor.clone());
    }

    fn was_picked(&self, path: &Path) -> bool {
        let chosen = self.chosen.lock().unwrap_or_else(PoisonError::into_inner);
        chosen.iter().any(|picked| picked == path)
    }

    /// Records a directory the user picked in the system picker.
    /// It stays valid until the next pick, so a failed attempt can be retried.
    pub fn choose(&self, path: PathBuf) {
        let mut chosen = self.chosen.lock().unwrap_or_else(PoisonError::into_inner);
        *chosen = vec![path];
    }
}

/// Whether `path` is the root of a workspace in the global database.
fn is_registered(path: &Path, services: &Services) -> Result<bool> {
    let known = services.global.recent_workspaces()?;
    Ok(known.iter().any(|workspace| {
        let Location::Path(root) = &workspace.location;
        root == path
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::test_env::TestEnv;

    #[test]
    fn open_chosen_refuses_a_path_nobody_chose() {
        let env = TestEnv::new();
        let stranger = env.dir("Segredos");
        let default_dir = env.home().join("Documentos/Folio");
        let slot = WorkspaceSlot::default();

        let result = slot.open_chosen(&stranger, &default_dir, &env.services);

        assert!(matches!(result, Err(Error::PathNotChosen(path)) if path == stranger));
        assert!(slot.current().is_none());
    }

    #[test]
    fn open_chosen_accepts_the_default_directory() {
        let env = TestEnv::new();
        let default_dir = env.dir("Documentos/Folio");
        let slot = WorkspaceSlot::default();

        let opened = slot.open_chosen(&default_dir, &default_dir, &env.services);

        assert_eq!(opened.unwrap().workspace.root(), default_dir);
    }

    #[test]
    fn open_chosen_accepts_a_registered_workspace() {
        let env = TestEnv::new();
        let known = env.dir("Trabalho");
        let default_dir = env.home().join("Documentos/Folio");
        drop(
            WorkspaceSlot::default()
                .open(&known, &env.services)
                .unwrap(),
        );
        let slot = WorkspaceSlot::default();

        let opened = slot.open_chosen(&known, &default_dir, &env.services);

        assert_eq!(opened.unwrap().workspace.root(), known);
    }

    #[test]
    fn open_chosen_accepts_a_directory_the_user_picked() {
        let env = TestEnv::new();
        let picked = env.dir("Escolhida");
        let default_dir = env.home().join("Documentos/Folio");
        let slot = WorkspaceSlot::default();
        slot.choose(picked.clone());

        let opened = slot.open_chosen(&picked, &default_dir, &env.services);

        assert_eq!(opened.unwrap().workspace.root(), picked);
    }

    #[test]
    fn a_new_pick_replaces_the_previous_one() {
        let env = TestEnv::new();
        let (first, second) = (env.dir("Primeira"), env.dir("Segunda"));
        let default_dir = env.home().join("Documentos/Folio");
        let slot = WorkspaceSlot::default();
        slot.choose(first.clone());
        slot.choose(second);

        let result = slot.open_chosen(&first, &default_dir, &env.services);

        assert!(matches!(result, Err(Error::PathNotChosen(_))));
    }

    #[test]
    fn nested_workspace_offers_its_ancestor_to_open() {
        let env = TestEnv::new();
        let ancestor = env.dir("Folio");
        std::fs::create_dir(ancestor.join(".folio")).unwrap();
        let inside = env.dir("Folio/Projeto");
        let default_dir = env.home().join("Documentos/Folio");
        let slot = WorkspaceSlot::default();
        slot.choose(inside.clone());

        let nested = slot.open_chosen(&inside, &default_dir, &env.services);
        let opened = slot.open_chosen(&ancestor, &default_dir, &env.services);

        assert!(matches!(nested, Err(Error::NestedWorkspace { ancestor: a }) if a == ancestor));
        assert_eq!(opened.unwrap().workspace.root(), ancestor);
    }

    #[test]
    fn create_chosen_refuses_a_path_nobody_chose_without_creating_it() {
        let env = TestEnv::new();
        let stranger = env.home().join("Novo/Dentro");
        let default_dir = env.home().join("Documentos/Folio");
        let slot = WorkspaceSlot::default();

        let result = slot.create_chosen(&stranger, &default_dir, "Geral", &env.services);

        assert!(matches!(result, Err(Error::PathNotChosen(path)) if path == stranger));
        assert!(!env.home().join("Novo").exists());
    }

    #[test]
    fn create_chosen_creates_and_opens_the_default_directory_with_its_project() {
        let env = TestEnv::new();
        let default_dir = env.home().join("Documentos/Folio");
        let slot = WorkspaceSlot::default();

        let created = slot
            .create_chosen(&default_dir, &default_dir, "Geral", &env.services)
            .unwrap();

        assert_eq!(created.workspace.root(), default_dir);
        assert!(default_dir.join("Geral").is_dir());
    }
}
