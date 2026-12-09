//! Which folders may become the inbox (spec 09, "Pasta da Entrada"): the
//! backend only stores what the user chose, never a path the WebView made up.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::db::GlobalDb;
use crate::{Error, Result};

/// The folder the user picked in the system picker, until the next pick.
#[derive(Default)]
pub struct InboxPick {
    picked: Mutex<Option<PathBuf>>,
}

impl InboxPick {
    /// Records a folder the user picked. It stays valid until the next pick,
    /// so a failed attempt can be retried.
    pub fn choose(&self, dir: PathBuf) {
        let mut picked = self.picked.lock().unwrap_or_else(PoisonError::into_inner);
        *picked = Some(dir);
    }

    /// Stores `dir` as the inbox folder if it is one the user chose: the
    /// `default` one, the last pick or the one already stored. Fails with
    /// `PathNotChosen` otherwise, and stores nothing.
    pub fn set_location(&self, dir: &Path, default: &Path, global: &GlobalDb) -> Result<()> {
        if dir != default && !self.was_picked(dir) && dir != global.inbox_location(default)? {
            return Err(Error::PathNotChosen(dir.to_path_buf()));
        }
        global.set_inbox_location(dir)
    }

    fn was_picked(&self, dir: &Path) -> bool {
        let picked = self.picked.lock().unwrap_or_else(PoisonError::into_inner);
        picked.as_deref() == Some(dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::test_env::TestEnv;

    #[test]
    fn set_location_refuses_a_path_nobody_chose_and_keeps_the_stored_one() {
        let env = TestEnv::new();
        let default = env.dir("Downloads");
        let stranger = env.dir("Segredos");
        let pick = InboxPick::default();

        let result = pick.set_location(&stranger, &default, &env.services.global);

        assert!(matches!(result, Err(Error::PathNotChosen(path)) if path == stranger));
        let stored = env.services.global.inbox_location(&default).unwrap();
        assert_eq!(stored, default);
    }

    #[test]
    fn set_location_accepts_the_default_folder() {
        let env = TestEnv::new();
        let default = env.dir("Downloads");

        InboxPick::default()
            .set_location(&default, &default, &env.services.global)
            .unwrap();

        let stored = env.services.global.inbox_location(Path::new("/x")).unwrap();
        assert_eq!(stored, default);
    }

    #[test]
    fn set_location_accepts_the_folder_the_user_picked() {
        let env = TestEnv::new();
        let default = env.dir("Downloads");
        let picked = env.dir("Baixados");
        let pick = InboxPick::default();
        pick.choose(picked.clone());

        pick.set_location(&picked, &default, &env.services.global)
            .unwrap();

        let stored = env.services.global.inbox_location(&default).unwrap();
        assert_eq!(stored, picked);
    }

    #[test]
    fn set_location_accepts_the_folder_already_stored() {
        let env = TestEnv::new();
        let default = env.dir("Downloads");
        let kept = env.dir("Antiga");
        env.services.global.set_inbox_location(&kept).unwrap();

        let result = InboxPick::default().set_location(&kept, &default, &env.services.global);

        assert!(result.is_ok());
    }

    #[test]
    fn a_new_pick_replaces_the_previous_one() {
        let env = TestEnv::new();
        let default = env.dir("Downloads");
        let (first, second) = (env.dir("Primeira"), env.dir("Segunda"));
        let pick = InboxPick::default();
        pick.choose(first.clone());
        pick.choose(second);

        let result = pick.set_location(&first, &default, &env.services.global);

        assert!(matches!(result, Err(Error::PathNotChosen(_))));
    }
}
