//! Acceptance tests of spec 12: encodings, separators, quotes, unclosed quotes
//! and the recognition of tables by the rest of the core.

use std::io::Read;

use super::feed::Feed;
use super::*;
use crate::documents::{Format, test_docs::write_doc};
use crate::workspace::Workspace;
use crate::workspace::test_env::TestEnv;
use uuid::Uuid;

fn table(workspace: &Workspace, name: &str, content: &[u8]) -> Uuid {
    let path = write_doc(workspace, name, content);
    workspace.index_file(&path).unwrap().unwrap().id
}

/// The texts of the row at `index` among the rows `open_table` returned.
fn opened_row(info: &TableInfo, index: usize) -> Vec<&str> {
    info.rows.rows[index]
        .iter()
        .map(|c| c.text.as_str())
        .collect()
}

#[test]
fn windows_1252_table_is_decoded_end_to_end() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(
        &workspace,
        "Dados.csv",
        b"nome;cidade\nJos\xe9;S\xe3o Paulo\n",
    );

    let info = workspace.open_table(id).unwrap();

    assert_eq!(info.encoding, Some(TableEncoding::Windows1252));
    assert_eq!(info.separator, Some(TableSeparator::Semicolon));
    assert_eq!(opened_row(&info, 0), ["Jos\u{e9}", "S\u{e3}o Paulo"]);
}

#[test]
fn utf16_table_with_bom_is_decoded_end_to_end() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let units = "nome,cidade\nJosé,São Paulo\n".encode_utf16();
    let bytes: Vec<u8> = units.flat_map(u16::to_le_bytes).collect();
    let id = table(
        &workspace,
        "Dados.csv",
        &[&[0xff, 0xfe][..], &bytes].concat(),
    );

    let info = workspace.open_table(id).unwrap();

    assert_eq!(info.encoding, Some(TableEncoding::Utf16Le));
    assert_eq!(opened_row(&info, 0), ["José", "São Paulo"]);
}

#[test]
fn pipe_table_keeps_quoted_separator_and_newline_in_one_field() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let id = table(&workspace, "Dados.csv", b"a|b\n\"x|y\nz\"|w\nq|r\n");

    let info = workspace.open_table(id).unwrap();

    assert_eq!(info.separator, Some(TableSeparator::Pipe));
    assert_eq!(opened_row(&info, 0), ["x|y\nz", "w"]);
    assert_eq!(opened_row(&info, 1), ["q", "r"]);
}

#[test]
fn unclosed_quote_with_default_limits_fails_the_row_without_hanging() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let tail = vec![b'z'; 20 * 1024 * 1024];
    let id = table(
        &workspace,
        "Dados.csv",
        &[b"n\nr0\n\"".as_slice(), &tail].concat(),
    );

    let rows = workspace.open_table(id).unwrap().rows;

    assert_eq!(rows.failed_after_row, Some(1));
    assert_eq!(rows.rows.len(), 1);
}

#[test]
fn feed_stops_reading_a_record_shortly_after_the_record_limit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.csv");
    std::fs::write(&path, vec![b'z'; 4 * 1024 * 1024]).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    let mut feed = Feed::new(file, 0, TableEncoding::Utf8, 1024 * 1024);
    let mut buffer = [0u8; 8 * 1024];
    let mut total = 0;

    let error = loop {
        match feed.read(&mut buffer) {
            Ok(count) => total += count,
            Err(error) => break error,
        }
    };

    assert!(Feed::is_record_too_large(&error));
    assert!(total <= 1024 * 1024 + buffer.len());
}

#[test]
fn csv_and_tsv_show_in_recents_search_and_tree_and_binary_csv_is_invalid() {
    let env = TestEnv::new();
    let workspace = env.open_workspace();
    let csv = table(&workspace, "Dados.csv", b"a,b\n1,2\n");
    table(&workspace, "Outro.tsv", b"a\tb\n");
    table(&workspace, "Binario.csv", b"a,b\0\n");
    workspace.record_opened(csv).unwrap();

    let recent = &workspace.recent_documents(5).unwrap()[0];
    let tree = workspace.documents_inside(None).unwrap();

    assert_eq!((recent.format, recent.valid), (Format::Csv, true));
    let shown: Vec<_> = tree.iter().map(|d| (d.name.as_str(), d.valid)).collect();
    assert_eq!(
        shown,
        [
            ("Binario.csv", false),
            ("Dados.csv", true),
            ("Outro.tsv", true)
        ]
    );
}
