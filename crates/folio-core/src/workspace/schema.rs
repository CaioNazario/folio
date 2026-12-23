//! Schema of the workspace database. Each spec appends its own migration;
//! a published entry is never edited (spec 02).

pub const MIGRATIONS: &[&str] = &[
    // Spec 02: a single row with the workspace's own id.
    "CREATE TABLE meta (
         id TEXT NOT NULL,
         created_at INTEGER NOT NULL
     );",
    // Spec 03: icons of projects and folders, by directory path.
    "CREATE TABLE icons (
         path BLOB PRIMARY KEY NOT NULL,
         icon TEXT NOT NULL
     );",
    // Spec 04: the document index, the metadata cache and conversion links.
    // `missing_since` marks a document gone from disk (spec 05).
    "CREATE TABLE documents (
         id TEXT PRIMARY KEY NOT NULL,
         path BLOB NOT NULL UNIQUE,
         format TEXT NOT NULL,
         valid INTEGER NOT NULL,
         protected INTEGER NOT NULL,
         size INTEGER NOT NULL,
         modified_at INTEGER NOT NULL,
         created_at INTEGER,
         hash BLOB,
         hash_size INTEGER,
         hash_modified_at INTEGER,
         missing_since INTEGER
     );
     CREATE TABLE document_metadata (
         document_id TEXT PRIMARY KEY NOT NULL
             REFERENCES documents (id) ON DELETE CASCADE,
         title TEXT,
         author TEXT,
         subject TEXT,
         keywords TEXT,
         doc_created_at INTEGER,
         doc_modified_at INTEGER,
         pages INTEGER,
         extra TEXT,
         extracted_size INTEGER NOT NULL,
         extracted_modified_at INTEGER NOT NULL
     );
     CREATE TABLE conversions (
         id TEXT PRIMARY KEY NOT NULL,
         source_id TEXT NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
         target_id TEXT NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
         source_format TEXT NOT NULL,
         target_format TEXT NOT NULL,
         converted_at INTEGER NOT NULL,
         source_modified_at INTEGER NOT NULL,
         target_modified_at INTEGER NOT NULL
     );
     CREATE INDEX conversions_by_source ON conversions (source_id);
     CREATE INDEX conversions_by_target ON conversions (target_id);",
    // Spec 05: filesystem identity (device and inode) for reconnecting files
    // moved outside Folio, and the lookups reconnection needs. The size
    // index only holds hashed documents: the only ones stage 2 can compare.
    "ALTER TABLE documents ADD COLUMN fs_dev INTEGER;
     ALTER TABLE documents ADD COLUMN fs_ino INTEGER;
     CREATE INDEX documents_by_fs_id ON documents (fs_dev, fs_ino);
     CREATE INDEX documents_hashed_by_size ON documents (size) WHERE hash IS NOT NULL;",
    // Spec 06: the normalized file name searches compare against, kept in
    // step with `path` by triggers so no operation can forget it.
    "ALTER TABLE documents ADD COLUMN name_norm TEXT NOT NULL DEFAULT '';
     UPDATE documents SET name_norm = folio_normalize(path);
     CREATE TRIGGER documents_name_norm_on_insert AFTER INSERT ON documents
     BEGIN
         UPDATE documents SET name_norm = folio_normalize(NEW.path) WHERE id = NEW.id;
     END;
     CREATE TRIGGER documents_name_norm_on_path AFTER UPDATE OF path ON documents
     BEGIN
         UPDATE documents SET name_norm = folio_normalize(NEW.path) WHERE id = NEW.id;
     END;
     CREATE TABLE favorites (
         id TEXT PRIMARY KEY NOT NULL,
         document_id TEXT REFERENCES documents (id) ON DELETE CASCADE,
         path BLOB,
         added_at INTEGER NOT NULL,
         CHECK ((document_id IS NULL) <> (path IS NULL))
     );
     CREATE UNIQUE INDEX favorites_by_document ON favorites (document_id)
         WHERE document_id IS NOT NULL;
     CREATE UNIQUE INDEX favorites_by_path ON favorites (path) WHERE path IS NOT NULL;
     CREATE TABLE recent_documents (
         document_id TEXT PRIMARY KEY NOT NULL
             REFERENCES documents (id) ON DELETE CASCADE,
         opened_at INTEGER NOT NULL,
         position REAL
     );
     CREATE INDEX recent_documents_by_opened_at ON recent_documents (opened_at);",
    // Spec 09: the last destination of "Mover para…" and of imports, a
    // single row that follows its directory like the other path tables.
    "CREATE TABLE last_destination (
         id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
         path BLOB NOT NULL
     );",
    // Spec 11: the Folio trash, one row per item in `.folio/trash/<id>/`.
    // `original_path` is empty for a file of the inbox.
    "CREATE TABLE trash (
         id TEXT PRIMARY KEY NOT NULL,
         original_path BLOB,
         kind TEXT NOT NULL,
         origin TEXT NOT NULL,
         name BLOB NOT NULL,
         deleted_at INTEGER NOT NULL
     );
     CREATE INDEX trash_by_deleted_at ON trash (deleted_at);",
    // Spec 12: what the user chose for a table, per document.
    "CREATE TABLE table_settings (
         document_id TEXT PRIMARY KEY NOT NULL
             REFERENCES documents (id) ON DELETE CASCADE,
         has_header INTEGER NOT NULL
     );",
    // Spec 12: what the user chose for each sheet of a spreadsheet, and the
    // second number of a position (spec 06): the sheet of a spreadsheet, the
    // chapter of an EPUB.
    "CREATE TABLE sheet_settings (
         document_id TEXT NOT NULL
             REFERENCES documents (id) ON DELETE CASCADE,
         sheet INTEGER NOT NULL,
         has_header INTEGER NOT NULL,
         PRIMARY KEY (document_id, sheet)
     );
     ALTER TABLE recent_documents ADD COLUMN position_part INTEGER;",
    // Specs 06 and 16: an ODT position saved before the paged reading is a
    // scroll fraction, not a page. `position_is_scroll` marks the old unit
    // until the Reader saves a page; no new position is saved with it.
    "ALTER TABLE recent_documents
         ADD COLUMN position_is_scroll INTEGER NOT NULL DEFAULT 0;
     UPDATE recent_documents SET position_is_scroll = 1
         WHERE position IS NOT NULL
           AND document_id IN (SELECT id FROM documents WHERE format = 'odt');",
    // Annotations of EPUB books: `start` and `end` count characters of the
    // text of the chapter.
    "CREATE TABLE annotations (
         id TEXT PRIMARY KEY NOT NULL,
         document_id TEXT NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
         chapter INTEGER NOT NULL,
         \"start\" INTEGER NOT NULL,
         \"end\" INTEGER NOT NULL,
         quote TEXT NOT NULL,
         style TEXT NOT NULL,
         color TEXT NOT NULL,
         note TEXT NOT NULL,
         created_at INTEGER NOT NULL,
         updated_at INTEGER NOT NULL
     );
     CREATE INDEX annotations_by_document ON annotations (document_id);",
];

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::*;
    use crate::db::functions::register_functions;
    use crate::db::migrate;

    /// Migrations up to and including spec 05.
    const UNTIL_SPEC_05: usize = 4;

    /// Migrations before the one of the sheets and chapters (spec 12).
    const BEFORE_SHEETS: usize = 8;
    /// Migrations before the one that marks scroll positions (spec 16).
    const BEFORE_ODT_PAGES: usize = 9;

    #[test]
    fn migration_fills_name_norm_of_existing_documents() {
        let mut conn = Connection::open_in_memory().unwrap();
        register_functions(&conn).unwrap();
        migrate(&mut conn, &MIGRATIONS[..UNTIL_SPEC_05]).unwrap();
        conn.execute(
            "INSERT INTO documents (id, path, format, valid, protected, size, modified_at)
             VALUES ('a', CAST('Faculdade/Relatório Q1.pdf' AS BLOB), 'pdf', 1, 0, 0, 0)",
            [],
        )
        .unwrap();

        migrate(&mut conn, MIGRATIONS).unwrap();

        let name_norm: String = conn
            .query_row("SELECT name_norm FROM documents", [], |row| row.get(0))
            .unwrap();
        assert_eq!(name_norm, "relatorio q1.pdf");
    }

    #[test]
    fn migration_keeps_the_position_of_recent_documents() {
        let mut conn = Connection::open_in_memory().unwrap();
        register_functions(&conn).unwrap();
        migrate(&mut conn, &MIGRATIONS[..BEFORE_SHEETS]).unwrap();
        conn.execute_batch(
            "INSERT INTO documents (id, path, format, valid, protected, size, modified_at)
                 VALUES ('a', CAST('Livro.pdf' AS BLOB), 'pdf', 1, 0, 0, 0);
             INSERT INTO recent_documents (document_id, opened_at, position)
                 VALUES ('a', 1, 12);",
        )
        .unwrap();

        migrate(&mut conn, MIGRATIONS).unwrap();

        let sql = "SELECT position, position_part FROM recent_documents";
        let stored: (f64, Option<i64>) = conn
            .query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        assert_eq!(stored, (12.0, None));
    }

    #[test]
    fn migration_marks_existing_odt_positions_as_scroll() {
        let mut conn = Connection::open_in_memory().unwrap();
        register_functions(&conn).unwrap();
        migrate(&mut conn, &MIGRATIONS[..BEFORE_ODT_PAGES]).unwrap();
        conn.execute_batch(
            "INSERT INTO documents (id, path, format, valid, protected, size, modified_at)
                 VALUES ('o', CAST('Carta.odt' AS BLOB), 'odt', 1, 0, 0, 0),
                        ('p', CAST('Livro.pdf' AS BLOB), 'pdf', 1, 0, 0, 0);
             INSERT INTO recent_documents (document_id, opened_at, position)
                 VALUES ('o', 1, 0.5), ('p', 1, 12);",
        )
        .unwrap();

        migrate(&mut conn, MIGRATIONS).unwrap();

        let sql = "SELECT document_id, position_is_scroll FROM recent_documents ORDER BY 1";
        let mut stmt = conn.prepare(sql).unwrap();
        let marks: Vec<(String, i64)> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(marks, [("o".to_string(), 1), ("p".to_string(), 0)]);
    }
}
