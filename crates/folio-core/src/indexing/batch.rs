//! One transaction around many index writes made through separate calls.

use std::marker::PhantomData;

use crate::Result;
use crate::workspace::Workspace;
use crate::workspace::connection::SharedConnection;

/// An open transaction on the workspace database. Dropping it without
/// [`Batch::commit`] rolls back, so an error halfway writes nothing. Until it
/// ends, the connection serves only the thread that opened it.
pub struct Batch<'a> {
    workspace: &'a Workspace,
    open: bool,
    /// Not `Send`: the batch ends on its own thread.
    _thread: PhantomData<*const ()>,
}

impl Workspace {
    /// Starts a transaction that the following index writes join.
    pub(crate) fn begin_batch(&self) -> Result<Batch<'_>> {
        let mut conn = self.conn.lock_for_batch();
        conn.execute_batch("BEGIN").map_err(|e| self.db_error(e))?;
        SharedConnection::keep(&mut conn);
        // With the connection still locked: the end of an earlier batch cannot
        // let go of this one.
        self.passes.hold();
        Ok(Batch {
            workspace: self,
            open: true,
            _thread: PhantomData,
        })
    }
}

impl Batch<'_> {
    pub fn commit(mut self) -> Result<()> {
        let workspace = self.workspace;
        self.end("COMMIT").map_err(|e| workspace.db_error(e))
    }

    /// Ends the transaction, rolling it back when `sql` fails, and lets the
    /// passes go before the connection is unlocked.
    fn end(&mut self, sql: &str) -> rusqlite::Result<()> {
        self.open = false;
        let conn = self.workspace.conn();
        let done = conn.execute_batch(sql);
        if done.is_err() {
            let _ = conn.execute_batch("ROLLBACK");
        }
        let rolled_back = sql != "COMMIT" || done.is_err();
        let ask = self.workspace.passes.let_go(rolled_back);
        self.workspace.conn.release(conn);
        if ask {
            self.workspace.passes.request();
        }
        done
    }
}

impl Drop for Batch<'_> {
    fn drop(&mut self) {
        if self.open {
            let _ = self.end("ROLLBACK");
        }
    }
}

#[cfg(test)]
mod tests;
