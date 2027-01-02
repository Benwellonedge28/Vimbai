#![forbid(unsafe_code)]
//! The acceptance tests of `docs/architecture/verified-store-cutover.md`: a move that cannot carry everything is refused,
//! a move cut off part way is taken up again and arrives whole and in order, and a destination whose figures differ from
//! the source's is not let serve.

use serde_json::{json, Value};
use vimbai_service_accounting::{chart, ledger_book, payroll as wages};
use vimbai_store::{BookScope, Graph, PlatformRecords, Records, JOURNAL_LINE};
use vimbai_store_move::verified::{move_verified, Progress, VerifiedReceipt};
use vimbai_store_move::{cutover, Store};
use vimbai_test_support::TestSchema;

/// Part of a move: fewer than the Book holds, more than one batch.
const SOME: usize = 120;

fn scope() -> BookScope {
    BookScope::new("user-1", "book-1")
}

fn folder(name: &str) -> std::path::PathBuf {
    let folder =
        std::env::temp_dir().join(format!("vimbai-verified-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    folder
}

/// A Book that has been used: a chart, two years of wages and the journal they wrote.
fn use_the_book(name: &str) {
    let store = Store::open(name).expect("a store");
    let graph = store.graph();
    chart::seed_opening_chart(graph, &scope(), "business").expect("a chart");
    // two years of wages, so the Book holds more than one batch of records
    let periods =
        (2025..=2026).flat_map(|year| (1..=12).map(move |month| format!("{year}-{month:02}")));
    for period in periods {
        wages::post_run(
            graph,
            &scope(),
            &json!({"period": period, "reference": format!("PAY {period}"), "gross": "1000.00", "paye": "200.00"}),
        )
        .expect("posted");
    }
}

fn finished(progress: Progress) -> VerifiedReceipt {
    match progress {
        Progress::Finished(receipt) => *receipt,
        Progress::Stopped { restored, of } => panic!("stopped at {restored} of {of}"),
    }
}

#[test]
fn cutover_refuses_a_dump_capped_below_the_actual_record_count() {
    let place = folder("capped");
    let from = format!("sqlite:{}", place.join("from.db").display());
    let to = format!("sqlite:{}", place.join("to.db").display());
    use_the_book(&from);
    let taken = vimbai_store::dump::Dump::everything(Store::open(&from).unwrap().graph())
        .expect("everything");
    let held = taken
        .manifest()
        .kinds
        .values()
        .map(|evidence| evidence.count)
        .max()
        .expect("some kinds");
    assert!(held > 3);
    let refused = cutover(&from, &to, held - 1).expect_err("a capped dump is refused");
    assert!(refused.to_string().contains("leave some out"), "{refused}");
    assert!(
        cutover(&from, &to, held).is_ok(),
        "a limit that fits is a plan"
    );
    let _ = std::fs::remove_dir_all(&place);
}

fn resume_after_interruption(from: &str, to: &str, note: &std::path::Path) {
    use_the_book(from);
    let first = move_verified(from, to, note, Some(SOME), false).expect("the first part");
    let Progress::Stopped { restored, of } = first else {
        panic!("the move was asked to stop part way")
    };
    assert_eq!(restored, SOME);
    assert!(of > restored, "there was more to carry");
    assert!(note.exists(), "the move wrote down how far it got");

    // another move into the same half-written destination, without the note, is refused
    let elsewhere = note.with_extension("other");
    let refused = move_verified(from, to, &elsewhere, None, false).expect_err("occupied");
    assert!(refused.to_string().contains("already holds"), "{refused}");

    let receipt = finished(move_verified(from, to, note, None, false).expect("taken up again"));
    assert!(receipt.resumed);
    assert!(
        receipt.schemas.0.is_some() && receipt.schemas.1.is_some(),
        "both databases name their schema"
    );
    assert!(receipt.may_switch(), "{}", receipt.to_text());
    assert_eq!(
        receipt.verification.source.records(),
        receipt.verification.arrived.records()
    );
    assert!(!note.exists(), "a move that matched leaves no note behind");

    // the destination lists the journal in the order it was written, and its chain still reads as one history
    let (source, destination) = (Store::open(from).unwrap(), Store::open(to).unwrap());
    let order = |graph: &dyn Graph| -> Vec<Value> {
        Records::new(graph, vimbai_store::JOURNAL_ENTRY)
            .every(&scope())
            .expect("the journal")
            .into_iter()
            .map(|entry| entry["id"].clone())
            .collect()
    };
    assert_eq!(order(source.graph()), order(destination.graph()));
    let chain = ledger_book::verify_chain(destination.graph(), &scope()).expect("a chain");
    assert_eq!(chain["valid"], json!(true), "{chain}");
}

#[test]
fn resume_after_interruption_keeps_sequence_and_evidence_complete() {
    let place = folder("resume");
    resume_after_interruption(
        &format!("sqlite:{}", place.join("from.db").display()),
        &format!("sqlite:{}", place.join("to.db").display()),
        &place.join("move.note"),
    );
    let _ = std::fs::remove_dir_all(&place);
}

#[test]
fn resume_after_interruption_into_postgres_keeps_sequence_and_evidence_complete() {
    let Some(database) = TestSchema::open("vimbai_resumed_move") else {
        eprintln!("no VIMBAI_TEST_POSTGRES, so this skips");
        return;
    };
    let place = folder("resume-postgres");
    resume_after_interruption(
        &format!("sqlite:{}", place.join("from.db").display()),
        &format!("postgres:{}", database.dsn()),
        &place.join("move.note"),
    );
    let _ = std::fs::remove_dir_all(&place);
}

#[test]
fn a_resumed_move_against_a_changed_source_is_refused() {
    let place = folder("changed");
    let from = format!("sqlite:{}", place.join("from.db").display());
    let to = format!("sqlite:{}", place.join("to.db").display());
    let note = place.join("move.note");
    use_the_book(&from);
    assert!(matches!(
        move_verified(&from, &to, &note, Some(SOME), false).expect("the first part"),
        Progress::Stopped { .. }
    ));
    wages::post_run(
        Store::open(&from).unwrap().graph(),
        &scope(),
        &json!({"period": "2027-01", "reference": "PAY 2027-01", "gross": "1000.00", "paye": "200.00"}),
    )
    .expect("the source moved on");
    let refused = move_verified(&from, &to, &note, None, false).expect_err("a changed source");
    assert!(refused.to_string().contains("has changed"), "{refused}");
    let _ = std::fs::remove_dir_all(&place);
}

#[test]
fn a_digest_or_trial_balance_mismatch_blocks_switching() {
    let place = folder("mismatch");
    let from = format!("sqlite:{}", place.join("from.db").display());
    let to = format!("sqlite:{}", place.join("to.db").display());
    let note = place.join("move.note");
    use_the_book(&from);
    let clean = finished(move_verified(&from, &to, &note, None, false).expect("a move"));
    assert!(clean.may_switch(), "{}", clean.to_text());

    // one journal line in the destination is changed by a cent after it arrived
    let destination = Store::open(&to).unwrap();
    let lines = PlatformRecords::new(destination.graph(), JOURNAL_LINE);
    let mut line = lines
        .every()
        .expect("the lines")
        .into_iter()
        .find(|line| {
            line["debit"]
                .as_str()
                .is_some_and(|debit| debit != "0" && !debit.is_empty())
        })
        .expect("a debit line");
    let debit = line["debit"].as_str().unwrap().to_string();
    line["debit"] = json!(format!("{debit}1"));
    lines.reinstate(&line).expect("changed");

    let source = vimbai_store::dump::Dump::everything(Store::open(&from).unwrap().graph())
        .expect("the source");
    let arrived =
        vimbai_store::dump::Dump::everything(destination.graph()).expect("the destination");
    let found = vimbai_store_move::verified::verify(&source, &arrived);
    assert!(!found.agrees());
    let said = found.differences.join("\n");
    assert!(said.contains("contents differ"), "{said}");
    assert!(said.contains("trial balance"), "{said}");
    let receipt = VerifiedReceipt {
        verification: found,
        ..clean.clone()
    };
    assert!(!receipt.may_switch());
    assert!(
        receipt.to_text().contains("Do not switch"),
        "{}",
        receipt.to_text()
    );

    // a rehearsal never switches, even when it matches
    let rehearsal = VerifiedReceipt {
        rehearsed: true,
        ..clean
    };
    assert!(!rehearsal.may_switch());
    let _ = std::fs::remove_dir_all(&place);
}
