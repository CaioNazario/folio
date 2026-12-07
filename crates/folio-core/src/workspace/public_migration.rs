//! Moving the Android workspace from the app's private folder to the public
//! `Documents/Folio` (spec 03, "Workspace no Android", "Migração").

use std::fs::{self, File};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use tempfile::TempDir;

use super::app_storage_store::AppStorageStore;
use super::validate::FOLIO_DIR;
use crate::db::GlobalDb;
use crate::integrity::{rename_no_replace, verify_copy};
use crate::paths::Location;
use crate::{Error, Result};

/// Prefix of the hidden folder the copy is staged in, next to the target.
const STAGING_PREFIX: &str = ".folio-migrate-";

/// What `migrate_to_public` did.
#[derive(Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub enum MigrationOutcome {
    /// The private workspace now lives in the public folder.
    Moved,
    /// The public folder already has something: nothing was joined.
    PublicNotEmpty,
    /// There is no private workspace.
    NothingToMove,
}

/// Moves the workspace at `private` to `public`, with its state in `store`;
/// the global database stops listing `private`.
pub fn migrate_to_public(
    private: &Path,
    public: &Path,
    store: &AppStorageStore,
    global: &GlobalDb,
) -> Result<MigrationOutcome> {
    if !private.join(FOLIO_DIR).is_dir() {
        return Ok(MigrationOutcome::NothingToMove);
    }
    if has_entries(public)? {
        return Ok(MigrationOutcome::PublicNotEmpty);
    }
    // Held to the end: the private workspace never opens mid-move.
    let (_guard, private_state) = store.hold(private)?;
    let staging = stage_copy(private, public)?;
    publish_staged(staging, public)?;
    move_state(store, &private_state, public)?;
    fs::remove_dir_all(private).map_err(|e| Error::io(private, e))?;
    forget(global, private)?;
    Ok(MigrationOutcome::Moved)
}

/// Takes `root` off the global list of known workspaces.
fn forget(global: &GlobalDb, root: &Path) -> Result<()> {
    let location = Location::Path(root.to_path_buf());
    let known = global.recent_workspaces()?;
    let Some(workspace) = known.into_iter().find(|known| known.location == location) else {
        return Ok(());
    };
    global.forget_workspace(workspace.id)
}

/// Whether `dir` exists with anything in it. Never joining folders keeps an
/// old install's leftovers, or the user's own folder, untouched.
fn has_entries(dir: &Path) -> Result<bool> {
    match fs::read_dir(dir) {
        Ok(mut entries) => Ok(entries.next().is_some()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(Error::io(dir, e)),
    }
}

/// Copies `private` into a hidden folder next to `public`, on the same
/// filesystem, checking every file. Dropping it deletes the copy.
fn stage_copy(private: &Path, public: &Path) -> Result<TempDir> {
    let parent = public
        .parent()
        .ok_or_else(|| Error::io(public, io::ErrorKind::InvalidInput))?;
    remove_leftover_staging(parent)?;
    let staging = tempfile::Builder::new()
        .prefix(STAGING_PREFIX)
        .tempdir_in(parent)
        .map_err(|e| Error::io(parent, e))?;
    copy_tree(private, staging.path())?;
    Ok(staging)
}

/// Deletes what an interrupted migration left in `parent`. Safe while the
/// private workspace's lock is held: no other migration is running.
fn remove_leftover_staging(parent: &Path) -> Result<()> {
    for entry in fs::read_dir(parent).map_err(|e| Error::io(parent, e))? {
        let entry = entry.map_err(|e| Error::io(parent, e))?;
        if entry
            .file_name()
            .as_bytes()
            .starts_with(STAGING_PREFIX.as_bytes())
        {
            remove_entry(&entry)?;
        }
    }
    Ok(())
}

/// Removes a directory with its contents, or anything else by itself; a
/// symlink is never followed.
fn remove_entry(entry: &fs::DirEntry) -> Result<()> {
    let path = entry.path();
    let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
    let removed = if is_dir {
        fs::remove_dir_all(&path)
    } else {
        fs::remove_file(&path)
    };
    removed.map_err(|e| Error::io(&path, e))
}

fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    for entry in fs::read_dir(from).map_err(|e| Error::io(from, e))? {
        let entry = entry.map_err(|e| Error::io(from, e))?;
        copy_entry(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

/// Directories and regular files; anything else (a symlink) is not a
/// document and is left behind.
fn copy_entry(from: &Path, to: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(from).map_err(|e| Error::io(from, e))?;
    if meta.is_dir() {
        fs::create_dir(to).map_err(|e| Error::io(to, e))?;
        return copy_tree(from, to);
    }
    if !meta.is_file() {
        return Ok(());
    }
    fs::copy(from, to).map_err(|e| Error::io(from, e))?;
    File::open(to)
        .and_then(|file| file.sync_all())
        .map_err(|e| Error::io(to, e))?;
    verify_copy(from, to)
}

/// Turns the checked copy into `public` without overwriting anything. An
/// empty `public` goes first; `rmdir` fails if something appeared in it.
fn publish_staged(staging: TempDir, public: &Path) -> Result<()> {
    match fs::remove_dir(public) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(Error::io(public, e)),
        _ => {}
    }
    rename_no_replace(staging.path(), public)?;
    let _published = staging.keep();
    Ok(())
}

/// Hands the private workspace's state (ids, favorites, trash records) to
/// the public one, dropping whatever state the public path had before.
fn move_state(store: &AppStorageStore, private_state: &Path, public: &Path) -> Result<()> {
    let to = store.state_dir(public)?;
    remove_dir_if_present(&to)?;
    fs::rename(private_state, &to).map_err(|e| Error::io(private_state, e))
}

fn remove_dir_if_present(dir: &Path) -> Result<()> {
    match fs::remove_dir_all(dir) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(Error::io(dir, e)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::*;
    use std::sync::Arc;

    use crate::favorites::FavoriteTarget;
    use crate::folio_trash::test_support::indexed;
    use crate::integrity::test_support::snapshot;
    use crate::testing::{ManualClock, SequentialIds};
    use crate::workspace::test_env::TestEnv;
    use crate::workspace::{Workspace, WorkspaceStore};

    struct Phone {
        storage: TempDir,
        app_data: TempDir,
        global: GlobalDb,
    }

    impl Phone {
        fn new() -> Self {
            let app_data = tempfile::tempdir().unwrap();
            let clock = Arc::new(ManualClock::at(1_000));
            let ids = Arc::new(SequentialIds::default());
            let global = GlobalDb::open(&app_data.path().join("folio.db"), clock, ids).unwrap();
            Self {
                storage: tempfile::tempdir().unwrap(),
                app_data,
                global,
            }
        }

        fn store(&self) -> AppStorageStore {
            AppStorageStore::new(self.app_data.path())
        }

        fn private(&self) -> PathBuf {
            self.storage.path().join("private").join("Folio")
        }

        fn public(&self) -> PathBuf {
            self.storage.path().join("Documents").join("Folio")
        }

        /// A private workspace, opened once, with `Projeto/Trabalho.pdf`.
        fn private_workspace(&self) {
            let project = self.private().join("Projeto");
            fs::create_dir_all(&project).unwrap();
            fs::write(project.join("Trabalho.pdf"), "conteúdo").unwrap();
            drop(self.store().open(&self.private(), &[]).unwrap());
            fs::create_dir_all(self.public().parent().unwrap()).unwrap();
        }

        fn migrate(&self) -> Result<MigrationOutcome> {
            migrate_to_public(&self.private(), &self.public(), &self.store(), &self.global)
        }
    }

    #[test]
    fn migrate_moves_private_workspace_into_public_dir() {
        let phone = Phone::new();
        phone.private_workspace();

        let outcome = phone.migrate().unwrap();

        assert_eq!(outcome, MigrationOutcome::Moved);
        let moved = phone.public().join("Projeto").join("Trabalho.pdf");
        assert_eq!(fs::read_to_string(moved).unwrap(), "conteúdo");
        assert!(!phone.private().exists());
    }

    #[test]
    fn migrate_carries_ids_favorites_and_trash_to_the_new_location() {
        let env = TestEnv::with_app_storage();
        let private = env.dir("private/Folio");
        let public = env.dir("Documents").join("Folio");
        let kept = {
            let workspace = Workspace::open(&private, &env.services).unwrap();
            let kept = indexed(&workspace, "Projeto/Trabalho.pdf");
            workspace.add_favorite_document(kept).unwrap();
            let old = indexed(&workspace, "Projeto/Velho.pdf");
            workspace.trash_document(old).unwrap();
            kept
        };

        let global = &env.services.global;
        migrate_to_public(&private, &public, &env.app_storage(), global).unwrap();

        let workspace = Workspace::open(&public, &env.services).unwrap();
        let favorite = &workspace.favorites().unwrap()[0];
        assert_eq!(favorite.target, FavoriteTarget::Document { id: kept });
        assert_eq!(workspace.list_trash().unwrap()[0].name, "Velho.pdf");
    }

    #[test]
    fn migrate_keeps_public_dir_untouched_when_it_already_has_documents() {
        let phone = Phone::new();
        phone.private_workspace();
        fs::create_dir_all(phone.public()).unwrap();
        fs::write(phone.public().join("Antigo.pdf"), "de antes").unwrap();
        let before = snapshot(phone.storage.path());

        let outcome = phone.migrate().unwrap();

        assert_eq!(outcome, MigrationOutcome::PublicNotEmpty);
        assert_eq!(snapshot(phone.storage.path()), before);
    }

    #[test]
    fn migrate_keeps_private_workspace_when_the_copy_fails() {
        let phone = Phone::new();
        phone.private_workspace();
        let unreadable = phone.private().join("Projeto").join("Bloqueado.pdf");
        fs::write(&unreadable, "sem leitura").unwrap();
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();

        let result = phone.migrate();

        assert!(matches!(result, Err(Error::Io { path, .. }) if path == unreadable));
        let documents = phone.public().parent().unwrap().to_path_buf();
        assert_eq!(fs::read_dir(documents).unwrap().count(), 0);
        let kept = phone.private().join("Projeto").join("Trabalho.pdf");
        assert_eq!(fs::read_to_string(kept).unwrap(), "conteúdo");
    }

    #[test]
    fn migrate_does_nothing_without_a_private_workspace() {
        let phone = Phone::new();
        fs::create_dir_all(phone.public().parent().unwrap()).unwrap();

        let outcome = phone.migrate().unwrap();

        assert_eq!(outcome, MigrationOutcome::NothingToMove);
        assert!(!phone.public().exists());
    }

    #[test]
    fn migrate_moves_into_an_empty_public_dir() {
        let phone = Phone::new();
        phone.private_workspace();
        fs::create_dir_all(phone.public()).unwrap();

        let outcome = phone.migrate().unwrap();

        assert_eq!(outcome, MigrationOutcome::Moved);
        assert!(
            phone
                .public()
                .join("Projeto")
                .join("Trabalho.pdf")
                .is_file()
        );
    }

    #[test]
    fn migrate_refuses_while_the_private_workspace_is_open() {
        let phone = Phone::new();
        phone.private_workspace();
        let _open = phone.store().open(&phone.private(), &[]).unwrap();

        let result = phone.migrate();

        assert!(matches!(result, Err(Error::WorkspaceInUse)));
        assert!(!phone.public().exists());
        assert!(
            phone
                .private()
                .join("Projeto")
                .join("Trabalho.pdf")
                .is_file()
        );
    }

    #[test]
    fn migrate_removes_a_leftover_staging_dir() {
        let phone = Phone::new();
        phone.private_workspace();
        let leftover = phone.public().with_file_name(".folio-migrate-interrompido");
        fs::create_dir_all(leftover.join("Projeto")).unwrap();
        fs::write(leftover.join("Projeto").join("Metade.pdf"), "parcial").unwrap();

        phone.migrate().unwrap();

        assert!(!leftover.exists());
    }

    #[test]
    fn migrate_forgets_the_private_workspace_in_the_global_database() {
        let env = TestEnv::with_app_storage();
        let private = env.dir("private/Folio");
        let public = env.dir("Documents").join("Folio");
        drop(Workspace::open(&private, &env.services).unwrap());
        let global = &env.services.global;

        migrate_to_public(&private, &public, &env.app_storage(), global).unwrap();

        let known: Vec<Location> = global
            .recent_workspaces()
            .unwrap()
            .into_iter()
            .map(|workspace| workspace.location)
            .collect();
        assert!(!known.contains(&Location::Path(private)));
    }
}
