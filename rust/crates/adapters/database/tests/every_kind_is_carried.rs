#![forbid(unsafe_code)]
//! A store move carries every kind of record the platform writes, or refuses.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use vimbai_store::dump::{Dump, KINDS, KINDS_OF_OTHER_CRATES};
use vimbai_store::fake::MemoryGraph;
use vimbai_store::postgres::PostgresGraph;
use vimbai_store::sqlite::SqliteGraph;
use vimbai_store::{Graph, PlatformRecords, RecordKind};
use vimbai_test_support::TestSchema;

fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            // what a test writes is not something the platform keeps
            if !["tests", "benches", "examples", "target"].contains(&name.as_ref()) {
                rust_files(&path, found);
            }
        } else if name.ends_with(".rs") {
            found.push(path);
        }
    }
}

/// Every `RecordKind::new("Label", "EDGE")` written outside a test module, wherever in the workspace it is.
fn declared() -> Vec<(String, String, PathBuf)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut files = Vec::new();
    for folder in ["crates", "apps"] {
        rust_files(&root.join(folder), &mut files);
    }
    let mut kinds = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).expect("a source file");
        let code = text.split("#[cfg(test)]\nmod ").next().unwrap_or("");
        for made in code.split("RecordKind::new(").skip(1) {
            let inside = made.split(')').next().unwrap_or("");
            let words: Vec<&str> = inside.split('"').skip(1).step_by(2).collect();
            assert_eq!(
                words.len(),
                2,
                "{}: a kind is written as two plain words, so this test can read it: {inside}",
                path.display()
            );
            kinds.push((words[0].to_string(), words[1].to_string(), path.clone()));
        }
    }
    kinds
}

fn all() -> impl Iterator<Item = &'static RecordKind> {
    KINDS.iter().chain(KINDS_OF_OTHER_CRATES)
}

#[test]
fn every_kind_in_the_workspace_is_on_the_list() {
    let found = declared();
    assert!(found.len() > 300, "only {} kinds were read", found.len());
    let missing: Vec<String> = found
        .iter()
        // the dump's own list proves nothing about itself
        .filter(|(_, _, path)| !path.ends_with("adapters/database/src/dump.rs"))
        // a store keeps and lists records by label alone, so the label is what has to be known: a ledger account and a
        // person's account are both `Account`, and one entry carries both
        .filter(|(label, _, _)| !all().any(|kind| kind.label == label))
        .map(|(label, _, path)| format!("{label} in {}", path.display()))
        .collect();
    assert!(
        missing.is_empty(),
        "a store move cannot carry these; add them to dump.rs: {missing:#?}"
    );
    let mut labels: Vec<&str> = all().map(|kind| kind.label).collect();
    let count = labels.len();
    labels.sort_unstable();
    labels.dedup();
    assert_eq!(labels.len(), count, "a kind is listed twice");
}

/// One record of each kind other crates keep, moved from one store to the other.
fn carried(from: &dyn Graph, to: &dyn Graph) {
    for kind in KINDS_OF_OTHER_CRATES {
        PlatformRecords::new(from, *kind)
            .reinstate(&json!({
                "id": format!("one-{}", kind.label),
                "book_id": "book-1",
                "user_id": "user-1",
                "amount": "12345678901234567890.000001",
            }))
            .expect("a record");
    }
    let (first, second) = (
        KINDS_OF_OTHER_CRATES[0].label,
        KINDS_OF_OTHER_CRATES[1].label,
    );
    from.create_edge(&format!("one-{first}"), "NAMES", &format!("one-{second}"))
        .expect("an edge");
    let taken = Dump::take(from, 10).expect("a dump");
    assert_eq!(taken.records.len(), KINDS_OF_OTHER_CRATES.len());
    let read = Dump::from_text(&taken.to_text()).expect("the dump as text");
    // a restore cut off half way, then run again from the start, arrives once and whole
    let half = read.records.len() / 2;
    assert_eq!(read.restore_records(to, 0, half).expect("half"), half);
    read.restore(to).expect("restored");
    read.restore_edges(to).expect("the edges again");
    let after = Dump::take(to, 10).expect("a second dump");
    assert_eq!(after.differences(&taken), Vec::<String>::new());
    assert_eq!(after.manifest(), taken.manifest());
    assert_eq!(after.edges.len(), 1, "an edge written twice is one edge");
}

#[test]
fn every_kind_of_another_crate_arrives() {
    let store = || SqliteGraph::in_memory().expect("a store");
    carried(&store(), &store());
    carried(&MemoryGraph::new(), &store());
}

#[test]
fn every_kind_of_another_crate_arrives_in_postgres() {
    let Some(database) = TestSchema::open("vimbai_every_kind") else {
        eprintln!("no VIMBAI_TEST_POSTGRES, so this skips");
        return;
    };
    let deployment = PostgresGraph::connect(database.dsn(), 2).expect("a store");
    carried(&SqliteGraph::in_memory().expect("a store"), &deployment);
}

/// The store breaks a tie in time by the order records were written, so a move has to write them in that order.
#[test]
fn records_are_listed_in_the_same_order_after_a_move() {
    fn listed(store: &dyn Graph) -> Vec<Value> {
        PlatformRecords::new(store, KINDS_OF_OTHER_CRATES[0])
            .list(10)
            .expect("a list")
    }
    let stores = || -> [Box<dyn Graph>; 2] {
        [
            Box::new(MemoryGraph::new()),
            Box::new(SqliteGraph::in_memory().expect("a store")),
        ]
    };
    for from in stores() {
        for (id, date) in [("one", "12-02"), ("two", "12-01"), ("three", "12-01")] {
            PlatformRecords::new(from.as_ref(), KINDS_OF_OTHER_CRATES[0])
                .reinstate(&json!({"id": id, "created_at": date}))
                .expect("a record");
        }
        let before = listed(from.as_ref());
        let ids: Vec<&str> = before.iter().filter_map(|row| row["id"].as_str()).collect();
        assert_eq!(ids, ["one", "three", "two"]);
        for to in stores() {
            Dump::take(from.as_ref(), 10)
                .expect("a dump")
                .restore(to.as_ref())
                .expect("restored");
            assert_eq!(listed(to.as_ref()), before);
        }
    }
}

#[test]
fn a_kind_this_build_does_not_know_stops_the_move() {
    let store = SqliteGraph::in_memory().expect("a store");
    PlatformRecords::new(&store, RecordKind::new("FromTheFuture", "OWNS_FUTURE"))
        .reinstate(&json!({"id": "one"}))
        .expect("a record");
    let error = Dump::take(&store, 10).expect_err("refused").to_string();
    assert!(error.contains("FromTheFuture"), "{error}");
}

#[test]
fn a_dump_that_would_leave_records_out_is_refused() {
    let store = SqliteGraph::in_memory().expect("a store");
    let records = PlatformRecords::new(&store, KINDS_OF_OTHER_CRATES[0]);
    for id in ["one", "two", "three"] {
        records.reinstate(&json!({"id": id})).expect("a record");
    }
    assert_eq!(Dump::take(&store, 3).expect("they fit").records.len(), 3);
    assert_eq!(
        Dump::take(&store, usize::MAX).expect("all").records.len(),
        3
    );
    let error = Dump::take(&store, 2).expect_err("refused").to_string();
    assert!(error.contains("more than 2"), "{error}");
}

#[test]
fn a_manifest_names_a_changed_figure_a_missing_record_and_nothing_when_they_agree() {
    use vimbai_store::dump::Manifest;
    let store = SqliteGraph::in_memory().expect("a store");
    let records = PlatformRecords::new(&store, KINDS_OF_OTHER_CRATES[0]);
    for (id, amount) in [("one", "10.00"), ("two", "20.00")] {
        records
            .reinstate(&json!({"id": id, "amount": amount}))
            .expect("a record");
    }
    let taken = Dump::everything(&store).expect("a dump");
    let manifest = taken.manifest();
    assert_eq!(manifest.records(), 2);
    let reread = Manifest::from_json(&manifest.to_json()).expect("read back");
    assert_eq!(reread, manifest);
    assert!(manifest.differences(&reread).is_empty());

    let mut reordered = taken.clone();
    reordered.records.reverse();
    assert_eq!(
        reordered.manifest().digest(),
        manifest.digest(),
        "order does not matter"
    );

    let mut changed = taken.clone();
    changed.records[0].record["amount"] = json!("10.01");
    let said = manifest.differences(&changed.manifest());
    assert!(
        said.iter().any(|line| line.contains("contents differ")),
        "{said:?}"
    );

    let mut short = taken.clone();
    short.records.pop();
    let said = manifest.differences(&short.manifest());
    assert!(
        said.iter()
            .any(|line| line.contains("2 in the source, 1 arrived")),
        "{said:?}"
    );
}
