//! One suite, every store Vimbai offers.
//!
//! A provider is only a provider if it answers these the same way. The in-memory graph, the file store and SQLite run
//! everywhere; Postgres runs wherever a server is available, which preflight provides. A test that skips is a test
//! nobody runs, so the Postgres case says out loud that it was skipped rather than passing quietly.

#![forbid(unsafe_code)]

mod conformance;

use std::path::PathBuf;

use vimbai_store::fake::MemoryGraph;
use vimbai_store::file::FileGraph;
use vimbai_store::postgres::PostgresGraph;
use vimbai_store::sqlite::SqliteGraph;
use vimbai_test_support::TestSchema;

/// A file path no other test shares, in the directory the test runner gives us.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vimbai-conformance-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir.join(name)
}

#[test]
fn the_memory_graph_keeps_the_rules() {
    let graph = MemoryGraph::new();
    conformance::every_rule(&graph, "book-memory");
    conformance::edges_are_data_or_refused(&graph, "book-memory-edges")
        .expect("edges are data here");
}

#[test]
fn the_file_store_keeps_the_rules() {
    let path = scratch("conformance-file.json");
    let _ = std::fs::remove_file(&path);
    let graph = FileGraph::open(&path).expect("a file store");
    conformance::every_rule(&graph, "book-file");
    conformance::edges_are_data_or_refused(&graph, "book-file-edges").expect("edges are data here");
}

#[test]
fn sqlite_keeps_the_rules() {
    let path = scratch("conformance.db");
    let _ = std::fs::remove_file(&path);
    let graph = SqliteGraph::open(&path).expect("a sqlite store");
    conformance::every_rule(&graph, "book-sqlite");
    conformance::edges_are_data_or_refused(&graph, "book-sqlite-edges")
        .expect("edges are data here");
}

#[test]
fn postgres_keeps_the_rules() {
    let Ok(dsn) = std::env::var("VIMBAI_TEST_POSTGRES") else {
        eprintln!("postgres: skipped, VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let graph = PostgresGraph::connect(&dsn, 2).expect("a postgres store");
    let book = format!("book-postgres-{}", std::process::id());
    conformance::every_rule(&graph, &book);
    conformance::edges_are_data_or_refused(&graph, &format!("{book}-edges"))
        .expect("edges are data here");
}

#[test]
fn every_store_reads_every_record_and_keeps_people_apart() {
    let memory = MemoryGraph::new();
    conformance::every_record_is_read_past_any_page(&memory, "PagedMemory", 2345);
    conformance::a_person_is_not_a_ledger_account(&memory, "book-memory-people");

    let path = scratch("conformance-paged.json");
    let _ = std::fs::remove_file(&path);
    let file = FileGraph::open(&path).expect("a file store");
    conformance::every_record_is_read_past_any_page(&file, "PagedFile", 1205);
    conformance::a_person_is_not_a_ledger_account(&file, "book-file-people");

    let path = scratch("conformance-paged.db");
    let _ = std::fs::remove_file(&path);
    let sqlite = SqliteGraph::open(&path).expect("a sqlite store");
    conformance::every_record_is_read_past_any_page(&sqlite, "PagedSqlite", 2345);
    conformance::a_person_is_not_a_ledger_account(&sqlite, "book-sqlite-people");
}

#[test]
fn postgres_reads_every_record_and_keeps_people_apart() {
    let Ok(dsn) = std::env::var("VIMBAI_TEST_POSTGRES") else {
        eprintln!("postgres: skipped, VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let graph = PostgresGraph::connect(&dsn, 2).expect("a postgres store");
    let run = std::process::id();
    conformance::every_record_is_read_past_any_page(&graph, &format!("PagedPostgres{run}"), 2345);
    conformance::a_person_is_not_a_ledger_account(&graph, &format!("book-postgres-people-{run}"));
}

#[test]
fn a_full_copy_is_taken_restored_and_compared() {
    let sqlite = |name: &str| {
        let path = scratch(name);
        let _ = std::fs::remove_file(&path);
        SqliteGraph::open(&path).expect("a sqlite store")
    };
    conformance::a_full_copy_is_taken_restored_and_compared(
        &MemoryGraph::new(),
        &sqlite("copied-from-memory.db"),
        "book-copy-memory",
    );
    let path = scratch("copied-to-file.json");
    let _ = std::fs::remove_file(&path);
    conformance::a_full_copy_is_taken_restored_and_compared(
        &sqlite("copied-from.db"),
        &FileGraph::open(&path).expect("a file store"),
        "book-copy-sqlite",
    );
}

#[test]
fn a_full_copy_is_taken_restored_and_compared_between_sqlite_and_postgres() {
    let (Some(one), Some(two)) = (
        TestSchema::open("vimbai_full_copy_in"),
        TestSchema::open("vimbai_full_copy_out"),
    ) else {
        eprintln!("postgres: skipped, VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let postgres =
        |schema: &TestSchema| PostgresGraph::connect(schema.dsn(), 2).expect("a postgres store");
    let path = scratch("copied-to-postgres.db");
    let _ = std::fs::remove_file(&path);
    conformance::a_full_copy_is_taken_restored_and_compared(
        &SqliteGraph::open(&path).expect("a sqlite store"),
        &postgres(&one),
        "book-copy-into-postgres",
    );
    let path = scratch("copied-from-postgres.db");
    let _ = std::fs::remove_file(&path);
    conformance::a_full_copy_is_taken_restored_and_compared(
        &postgres(&one),
        &SqliteGraph::open(&path).expect("a sqlite store"),
        "book-copy-out-of-postgres",
    );
    conformance::a_full_copy_is_taken_restored_and_compared(
        &postgres(&one),
        &postgres(&two),
        "book-copy-postgres-to-postgres",
    );
}
