//! The one connection of a workspace, shared by threads. While a batch is
//! open only the thread that opened it uses the connection; the others wait
//! for its end, so their writes never join its transaction. What only reads
//! for a screen does not wait.

use std::ops::{Deref, DerefMut};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};

use rusqlite::Connection;

pub(crate) struct SharedConnection {
    slot: Mutex<Slot>,
    released: Condvar,
}

struct Slot {
    conn: Connection,
    /// The thread of the open batch.
    owner: Option<ThreadId>,
    /// How many threads wait to use the connection.
    queued: usize,
    /// How many batches wait to open, for the tests to know.
    #[cfg(test)]
    batches_queued: usize,
}

/// The connection, locked.
pub(crate) struct ConnectionGuard<'a>(MutexGuard<'a, Slot>);

/// The connection, locked for a read that does not wait.
pub(crate) struct ReadGuard<'a>(MutexGuard<'a, Slot>);

impl SharedConnection {
    pub(crate) fn new(conn: Connection) -> Self {
        let slot = Slot {
            conn,
            owner: None,
            queued: 0,
            #[cfg(test)]
            batches_queued: 0,
        };
        Self {
            slot: Mutex::new(slot),
            released: Condvar::new(),
        }
    }

    /// The connection of a workspace being closed, which nobody else can use.
    pub(crate) fn closing(&mut self) -> &mut Connection {
        let slot = self.slot.get_mut();
        &mut slot.unwrap_or_else(PoisonError::into_inner).conn
    }

    /// The connection, after the batch of another thread ends.
    pub(crate) fn lock(&self) -> ConnectionGuard<'_> {
        let current = thread::current().id();
        let taken = |slot: &mut Slot| slot.owner.is_some_and(|owner| owner != current);
        let mut slot = self.slot();
        if taken(&mut slot) {
            slot.queued += 1;
            slot = self.wait_while(slot, taken);
            slot.queued -= 1;
            self.released.notify_all();
        }
        ConnectionGuard(slot)
    }

    /// [`Self::lock`] to open a batch: it also lets through who is already
    /// waiting, so that batch after batch never keeps them out.
    pub(crate) fn lock_for_batch(&self) -> ConnectionGuard<'_> {
        let current = thread::current().id();
        let others_first = |slot: &mut Slot| match slot.owner {
            Some(owner) => owner != current,
            None => slot.queued > 0,
        };
        let mut slot = self.slot();
        #[cfg(test)]
        {
            slot.batches_queued += 1;
        }
        slot = self.wait_while(slot, others_first);
        #[cfg(test)]
        {
            slot.batches_queued -= 1;
        }
        ConnectionGuard(slot)
    }

    #[cfg(test)]
    pub(crate) fn batches_queued(&self) -> usize {
        self.slot().batches_queued
    }

    /// Wakes who waits before any batch ends, as a condition variable may.
    #[cfg(test)]
    pub(crate) fn wake_waiting(&self) {
        self.released.notify_all();
    }

    #[cfg(test)]
    pub(crate) fn queued(&self) -> usize {
        self.slot().queued
    }

    /// The connection, even with the batch of another thread open: it sees
    /// what the batch has written so far, which may still be rolled back. Only
    /// for reads that are shown and decide no write.
    pub(crate) fn read(&self) -> ReadGuard<'_> {
        ReadGuard(self.slot())
    }

    /// Keeps the connection for this thread until [`Self::release`].
    pub(crate) fn keep(guard: &mut ConnectionGuard<'_>) {
        guard.0.owner = Some(thread::current().id());
    }

    pub(crate) fn release(&self, mut guard: ConnectionGuard<'_>) {
        guard.0.owner = None;
        drop(guard);
        self.released.notify_all();
    }

    /// Not [`Condvar::wait_while`]: once the mutex is poisoned it returns at
    /// the first wake, with the condition still holding.
    fn wait_while<'a>(
        &self,
        mut slot: MutexGuard<'a, Slot>,
        mut condition: impl FnMut(&mut Slot) -> bool,
    ) -> MutexGuard<'a, Slot> {
        while condition(&mut slot) {
            let woken = self.released.wait(slot);
            slot = woken.unwrap_or_else(PoisonError::into_inner);
        }
        slot
    }

    fn slot(&self) -> MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Deref for ConnectionGuard<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.0.conn
    }
}

impl DerefMut for ConnectionGuard<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        &mut self.0.conn
    }
}

impl Deref for ReadGuard<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.0.conn
    }
}
