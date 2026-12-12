//! The books open in a workspace (spec 14, "Commands"): each keeps its
//! package in memory while it is open.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use uuid::Uuid;

use std::path::PathBuf;

use super::package::Opf;
use crate::documents::file_facts::FileFacts;
use crate::size_limit::MAX_DOCUMENT_BYTES;

/// An open book.
pub struct EpubSession {
    /// The bytes of the package: the only copy.
    pub bytes: Vec<u8>,
    pub opf: Opf,
    /// Where the book is and how it was when opened, to notice a change.
    pub path: PathBuf,
    pub facts: FileFacts,
}

/// The books open in a workspace, by document.
pub struct EpubSessions {
    open: Mutex<HashMap<Uuid, Arc<EpubSession>>>,
    max_bytes: Mutex<u64>,
}

impl Default for EpubSessions {
    fn default() -> Self {
        Self {
            open: Mutex::default(),
            max_bytes: Mutex::new(MAX_DOCUMENT_BYTES),
        }
    }
}

impl EpubSessions {
    /// The most bytes a book may have, on disk and inflated.
    pub fn max_bytes(&self) -> u64 {
        *self
            .max_bytes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the limit, so tests can make it small.
    #[cfg(test)]
    pub fn use_max_bytes(&self, max_bytes: u64) {
        *self
            .max_bytes
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = max_bytes;
    }

    pub fn insert(&self, id: Uuid, session: EpubSession) -> Arc<EpubSession> {
        let session = Arc::new(session);
        self.lock().insert(id, session.clone());
        session
    }

    pub fn get(&self, id: Uuid) -> Option<Arc<EpubSession>> {
        self.lock().get(&id).cloned()
    }

    /// Lets go of the book `id`.
    pub fn remove(&self, id: Uuid) {
        self.lock().remove(&id);
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, Arc<EpubSession>>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
