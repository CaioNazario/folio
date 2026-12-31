//! The drawings left behind that still run. Their documents are not tried
//! again until they end.

use std::collections::HashSet;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::shelf::Key;

/// With this many of them no other drawing begins: each may hold much memory.
const MOST: usize = 2;

#[derive(Default)]
pub(super) struct LeftBehind {
    drawings: Mutex<HashSet<Key>>,
    ended: Condvar,
}

impl LeftBehind {
    fn drawings(&self) -> MutexGuard<'_, HashSet<Key>> {
        self.drawings.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn add(&self, key: Key) {
        self.drawings().insert(key);
    }

    pub(super) fn remove(&self, key: &Key) {
        self.drawings().remove(key);
        self.ended.notify_all();
    }

    pub(super) fn is_empty(&self) -> bool {
        self.drawings().is_empty()
    }

    pub(super) fn has(&self, key: &Key) -> bool {
        self.drawings().contains(key)
    }

    #[cfg(test)]
    pub(super) fn is_full(&self) -> bool {
        self.drawings().len() >= MOST
    }

    /// Waits up to `deadline` for one of them to end when they are too many;
    /// `false` when they still are.
    pub(super) fn wait_for_room(&self, deadline: Duration) -> bool {
        let full = |drawings: &mut HashSet<Key>| drawings.len() >= MOST;
        let waited = self
            .ended
            .wait_timeout_while(self.drawings(), deadline, full);
        let (drawings, _) = waited.unwrap_or_else(PoisonError::into_inner);
        drawings.len() < MOST
    }
}
