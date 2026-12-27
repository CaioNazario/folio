//! Index rows tied to a directory path: carried when the directory is
//! renamed or moved through Folio (spec 03), dropped when it vanished
//! outside Folio (spec 05).

use rusqlite::Connection;

use super::columns::WITHIN;
use crate::paths::RelativePath;

/// Tables whose rows are tied to a path that moves with its directory.
#[derive(Debug, Clone, Copy)]
pub enum PathTable {
    Icons,
    Documents,
    /// Only favorites of directories have a path (spec 06).
    Favorites,
    /// The destination of the last move from the inbox or import (spec 09).
    LastDestination,
}

impl PathTable {
    fn name(self) -> &'static str {
        match self {
            Self::Icons => "icons",
            Self::Documents => "documents",
            Self::Favorites => "favorites",
            Self::LastDestination => "last_destination",
        }
    }
}

/// Where the index keeps a missing document whose path was taken, followed by
/// its id (spec 05). A hidden folder, so the scan never walks into it and
/// Folio creates none; a valid path, so an older version still reads the index.
pub const SET_ASIDE_DIR: &str = ".folio-missing/";

/// Takes the missing documents at `path`, or inside it, out of the way of
/// what is there now: paths are unique. They keep their id and what is tied to
/// it, under a reserved path, until their file is found again or they expire.
pub fn set_missing_aside(conn: &Connection, path: &RelativePath) -> rusqlite::Result<()> {
    let (path, lower, upper) = within_params(path);
    let sql = format!(
        "UPDATE documents SET path = CAST(?4 || id AS BLOB)
         WHERE missing_since IS NOT NULL AND {WITHIN}"
    );
    conn.execute(&sql, (path, lower, upper, SET_ASIDE_DIR))
        .map(drop)
}

/// Moves the rows of `table` at the directory `from` and inside it to the
/// same place under `to`. Rows already under `to` are stale: that path did
/// not exist on disk until now, so they are dropped first; missing documents
/// there are set aside instead.
pub fn rebase_paths(
    conn: &Connection,
    table: PathTable,
    from: &RelativePath,
    to: &RelativePath,
) -> rusqlite::Result<()> {
    if matches!(table, PathTable::Documents) {
        set_missing_aside(conn, to)?;
    }
    let table = table.name();
    conn.execute(
        &format!("DELETE FROM {table} WHERE {WITHIN}"),
        within_params(to),
    )?;
    for old in paths_within(conn, table, from)? {
        let new = old.rebase(from, to);
        conn.execute(
            &format!("UPDATE {table} SET path = ?2 WHERE path = ?1"),
            (&old, &new),
        )?;
    }
    Ok(())
}

fn within_params(dir: &RelativePath) -> (&RelativePath, Vec<u8>, Vec<u8>) {
    let (lower, upper) = dir.descendant_bounds();
    (dir, lower, upper)
}

fn paths_within(
    conn: &Connection,
    table: &str,
    dir: &RelativePath,
) -> rusqlite::Result<Vec<RelativePath>> {
    conn.prepare(&format!("SELECT path FROM {table} WHERE {WITHIN}"))?
        .query_map(within_params(dir), |row| row.get(0))?
        .collect()
}

/// Every path in `table`; rows without one (document favorites) are skipped.
pub fn table_paths(conn: &Connection, table: PathTable) -> rusqlite::Result<Vec<RelativePath>> {
    let sql = format!("SELECT path FROM {} WHERE path IS NOT NULL", table.name());
    conn.prepare(&sql)?
        .query_map([], |row| row.get(0))?
        .collect()
}

/// Drops the row of `table` at exactly `path`.
pub fn delete_path(
    conn: &Connection,
    table: PathTable,
    path: &RelativePath,
) -> rusqlite::Result<()> {
    let sql = format!("DELETE FROM {} WHERE path = ?1", table.name());
    conn.execute(&sql, [path]).map(drop)
}
