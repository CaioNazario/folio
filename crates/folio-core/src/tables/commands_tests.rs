//! Tests of the table commands.

use super::*;
use crate::Error;
use crate::documents::test_docs::write_doc;
use crate::recents::ReadingPosition;
use crate::tables::{TableEncoding, TableLimits, TableSeparator};
use crate::workspace::test_env::TestEnv;

fn table(workspace: &Workspace, name: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, name, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

fn texts(rows: &TableRows) -> Vec<Vec<&str>> {
    let mut texts = Vec::new();
    for row in &rows.rows {
        texts.push(row.iter().map(|cell| cell.text.as_str()).collect());
    }
    texts
}

#[test]
fn open_table_returns_header_columns_and_first_rows() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"name,city\nAna,Rio\nBia,SP\n");

    let info = workspace.open_table(id).unwrap();

    assert_eq!(info.columns, ["name", "city"]);
    assert_eq!(
        (info.encoding, info.separator),
        (Some(TableEncoding::Utf8), Some(TableSeparator::Comma))
    );
    assert_eq!((info.has_header, info.header_guessed), (true, true));
    assert_eq!(texts(&info.rows), [["Ana", "Rio"], ["Bia", "SP"]]);
}

#[test]
fn open_table_returns_the_saved_position() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a,b\n1,2\n");
    workspace.record_opened(id).unwrap();
    workspace
        .save_position(id, ReadingPosition::Row { row: 2 })
        .unwrap();

    let info = workspace.open_table(id).unwrap();

    assert_eq!(info.position, Some(ReadingPosition::Row { row: 2 }));
}

#[test]
fn open_table_returns_no_position_when_never_read() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a,b\n1,2\n");

    let info = workspace.open_table(id).unwrap();

    assert_eq!(info.position, None);
}

#[test]
fn open_table_of_invalid_csv_returns_invalid_document() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a,b\0\n1,2\n");

    let result = workspace.open_table(id);

    assert!(matches!(result, Err(Error::InvalidDocument(_))));
}

#[test]
fn open_table_of_non_csv_document_returns_invalid_document() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Livro.pdf", b"%PDF-1.7\n");

    let result = workspace.open_table(id);

    assert!(matches!(result, Err(Error::InvalidDocument(_))));
}

#[test]
fn open_table_of_a_file_gone_from_disk_returns_document_not_found() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a,b\n1,2\n");
    std::fs::remove_file(workspace.root().join("Dados.csv")).unwrap();

    let result = workspace.open_table(id);

    assert!(matches!(result, Err(Error::DocumentNotFound(found)) if found == id));
}

#[test]
fn open_table_has_no_128_mib_limit() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Grande.csv", b"a,b\n1,2\n");
    let file = std::fs::OpenOptions::new()
        .append(true)
        .open(workspace.root().join("Grande.csv"))
        .unwrap();
    file.set_len(129 * 1024 * 1024).unwrap();

    let result = workspace.open_table(id);

    assert!(result.is_ok());
}

#[test]
fn table_rows_works_when_the_file_is_unchanged() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\nr1\nr2\nr3\n");
    workspace.open_table(id).unwrap();

    let rows = workspace.table_rows(id, 1, 2).unwrap();

    assert_eq!(texts(&rows), [["r1"], ["r2"]]);
}

#[test]
fn table_rows_without_open_table_opens_it() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\nr1\n");

    let rows = workspace.table_rows(id, 0, 5).unwrap();

    assert_eq!(texts(&rows), [["r0"], ["r1"]]);
}

#[test]
fn table_rows_returns_document_changed_when_the_size_changed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\n");
    workspace.open_table(id).unwrap();
    std::fs::write(workspace.root().join("Dados.csv"), b"n\nr0\nr1\n").unwrap();

    let result = workspace.table_rows(id, 0, 5);

    assert!(matches!(result, Err(Error::DocumentChanged(changed)) if changed == id));
}

#[test]
fn table_rows_returns_document_changed_when_only_the_modified_time_changed() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\n");
    workspace.open_table(id).unwrap();
    let file = std::fs::File::options()
        .write(true)
        .open(workspace.root().join("Dados.csv"))
        .unwrap();
    file.set_modified(std::time::SystemTime::UNIX_EPOCH)
        .unwrap();

    let result = workspace.table_rows(id, 0, 5);

    assert!(matches!(result, Err(Error::DocumentChanged(changed)) if changed == id));
}

#[test]
fn table_rows_returns_not_found_for_an_unknown_document() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    let result = workspace.table_rows(Uuid::from_u128(9), 0, 5);

    assert!(matches!(result, Err(Error::DocumentNotFound(_))));
}

#[test]
fn set_table_header_is_saved_and_applies_on_next_open() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a,b\nc,d\n");
    assert!(workspace.open_table(id).unwrap().has_header);

    workspace.set_table_header(id, false).unwrap();
    let info = workspace.open_table(id).unwrap();

    assert_eq!((info.has_header, info.header_guessed), (false, false));
    assert_eq!(info.columns, ["A", "B"]);
}

#[test]
fn saved_header_choice_overrides_the_guess() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"1,2\n3,4\n");
    assert!(!workspace.open_table(id).unwrap().has_header);

    let info = workspace.set_table_header(id, true).unwrap();

    assert_eq!((info.has_header, info.header_guessed), (true, false));
    assert_eq!(info.columns, ["1", "2"]);
    assert_eq!(texts(&info.rows), [["3", "4"]]);
}

#[test]
fn set_table_header_can_be_flipped_back() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a,b\nc,d\n");

    workspace.set_table_header(id, false).unwrap();
    workspace.set_table_header(id, true).unwrap();

    assert!(workspace.open_table(id).unwrap().has_header);
}

#[test]
fn set_table_header_returns_not_found_for_an_unknown_document() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();

    let result = workspace.set_table_header(Uuid::from_u128(9), true);

    assert!(matches!(result, Err(Error::DocumentNotFound(_))));
}

#[test]
fn closing_the_table_stops_its_counting_and_drops_its_index() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\n");
    workspace.open_table(id).unwrap();
    let index = workspace.tables.get(id).unwrap().index.clone();

    workspace.close_table(id);

    assert!(workspace.tables.get(id).is_none());
    for _ in 0..200 {
        if Arc::strong_count(&index) == 1 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the counting thread is still running");
}

/// The rows of the whole table, once its counting is complete.
fn counted_rows(workspace: &Workspace, id: Uuid) -> TableRows {
    for _ in 0..500 {
        let rows = workspace.table_rows(id, 0, 500).unwrap();
        if rows.complete {
            return rows;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the counting did not finish");
}

#[test]
fn reopening_a_table_stops_the_previous_counting() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\n");
    workspace.open_table(id).unwrap();
    let first = workspace.tables.get(id).unwrap().index.clone();

    workspace.open_table(id).unwrap();

    for _ in 0..200 {
        if Arc::strong_count(&first) == 1 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the first counting is still running");
}

#[test]
fn the_header_row_is_not_counted_as_data() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\nr1\nr2\n");

    let rows = counted_rows(&workspace, id);

    assert_eq!(rows.counted, 3);
}

#[test]
fn a_request_above_the_maximum_is_clamped() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    workspace.tables.use_limits(TableLimits {
        max_rows: 2,
        ..TableLimits::default()
    });
    let id = table(&workspace, "Dados.csv", b"n\nr0\nr1\nr2\nr3\n");

    let rows = workspace.table_rows(id, 0, 100).unwrap();

    assert_eq!(texts(&rows), [["r0"], ["r1"]]);
}

#[test]
fn an_oversized_record_gives_the_rows_before_it_and_its_data_row() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    workspace.tables.use_limits(TableLimits {
        max_record_bytes: 100,
        ..TableLimits::default()
    });
    let content = [b"n\nr0\n\"".as_slice(), &[b'z'; 300]].concat();
    let id = table(&workspace, "Dados.csv", &content);

    let rows = workspace.table_rows(id, 0, 10).unwrap();

    assert_eq!(
        (texts(&rows), rows.failed_after_row),
        (vec![vec!["r0"]], Some(1))
    );
}

#[test]
fn encoding_is_decided_by_the_start_and_a_later_bad_byte_becomes_a_replacement() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    workspace.tables.use_limits(TableLimits {
        probe_bytes: 8,
        ..TableLimits::default()
    });
    let id = table(&workspace, "Dados.csv", b"a,b\n1,2\nc,caf\xe9\n");

    let info = workspace.open_table(id).unwrap();

    assert_eq!(info.encoding, Some(TableEncoding::Utf8));
    assert_eq!(texts(&info.rows)[1], ["c", "caf\u{fffd}"]);
}

#[test]
fn csv_metadata_gets_its_row_count_when_the_counting_completes() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\nr1\nr2\n");
    assert_eq!(
        workspace
            .document_metadata(id)
            .unwrap()
            .unwrap()
            .extra
            .get("rows"),
        None
    );

    counted_rows(&workspace, id);

    let metadata = workspace.document_metadata(id).unwrap().unwrap();
    assert_eq!(metadata.extra.get("rows"), Some(&serde_json::json!(3)));
}

#[test]
fn csv_metadata_drops_its_row_count_when_the_file_changes() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\nr1\n");
    counted_rows(&workspace, id);
    std::fs::write(workspace.root().join("Dados.csv"), b"n\nr0\nr1\nr2\nr3\n").unwrap();

    let metadata = workspace.document_metadata(id).unwrap().unwrap();

    assert_eq!(metadata.extra.get("rows"), None);
}

#[test]
fn file_with_only_one_row_guesses_by_the_same_rule() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let words = table(&workspace, "Texto.csv", b"name,city\n");
    let numbers = table(&workspace, "Numeros.csv", b"1,2\n");

    assert!(workspace.open_table(words).unwrap().has_header);
    assert!(!workspace.open_table(numbers).unwrap().has_header);
}

#[test]
fn progress_reports_counted_and_complete() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let body: String = (0..3_000).map(|i| format!("r{i}\n")).collect();
    let id = table(&workspace, "Dados.csv", format!("n\n{body}").as_bytes());

    let done = counted_rows(&workspace, id);

    assert_eq!((done.counted, done.complete), (3_000, true));
}

#[test]
fn reopening_rebuilds_the_index() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nr0\nr1\n");
    assert_eq!(counted_rows(&workspace, id).counted, 2);
    workspace.close_table(id);
    std::fs::write(
        workspace.root().join("Dados.csv"),
        b"n\nr0\nr1\nr2\nr3\nr4\n",
    )
    .unwrap();

    workspace.open_table(id).unwrap();

    assert_eq!(counted_rows(&workspace, id).counted, 5);
}

#[test]
fn document_changed_does_not_return_mixed_rows() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"n\nold0\nold1\n");
    workspace.open_table(id).unwrap();
    std::fs::write(workspace.root().join("Dados.csv"), b"n\nnew0\nnew1\nnew2\n").unwrap();

    let changed = workspace.table_rows(id, 0, 5);
    let reopened = workspace.table_rows(id, 0, 5).unwrap();

    assert!(matches!(changed, Err(Error::DocumentChanged(_))));
    assert_eq!(texts(&reopened), [["new0"], ["new1"], ["new2"]]);
}

#[test]
fn csv_metadata_has_no_pages() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a,b\n1,2\n");

    let metadata = workspace.document_metadata(id).unwrap().unwrap();

    assert_eq!(metadata.pages, None);
}

#[test]
fn csv_metadata_extra_rows_is_absent_before_count_finishes() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a,b\n1,2\n");

    let metadata = workspace.document_metadata(id).unwrap().unwrap();

    assert_eq!(metadata.extra.get("rows"), None);
}

#[test]
fn table_rows_of_a_wide_csv_are_capped_by_cells() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(
        &workspace,
        "Larga.csv",
        b"a,b,c,d\n1,2,3,4\n5,6,7,8\n9,10,11,12\n",
    );
    workspace.tables.use_limits(TableLimits {
        max_chunk_cells: 8,
        ..TableLimits::default()
    });

    let info = workspace.open_table(id).unwrap();
    let rows = workspace.table_rows(id, 0, 500).unwrap();

    assert_eq!((info.rows.rows.len(), rows.rows.len()), (2, 2));
}
