//! A whole run over a small Book.

use serde_json::json;

use crate::financial_integrity::check_catalogue::Check;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::engine::run;
use crate::financial_integrity::evidence::{ChainEvidence, Evidence};
use crate::financial_integrity::request::IntegrityRequest;
use crate::foundation::results::Grade;
use crate::foundation::ServiceScope;
use crate::journal_read::journal_reader::from_rows;

fn entry(id: &str, debit: &str, credit: &str) -> serde_json::Value {
    json!({"id": id, "status": "posted", "entry_date": "2026-03-02", "lines": [
        {"account_number": "1000", "debit": debit, "credit": "0", "line_no": 1},
        {"account_number": "4000", "debit": "0", "credit": credit, "line_no": 2}
    ]})
}

fn evidence(rows: &[serde_json::Value]) -> Evidence {
    let mut found = Evidence::of_journal(
        ServiceScope::book("u", "b").unwrap(),
        1,
        from_rows("b", rows).unwrap(),
        ["1000".to_owned(), "4000".to_owned()].into_iter().collect(),
    );
    found.expected_entries = Some(
        rows.iter()
            .map(|row| row["id"].as_str().unwrap().to_owned())
            .collect(),
    );
    found
}

#[test]
fn a_sound_book_earns_complete_and_a_missing_stamp_walk_stops_it_short_of_verified() {
    let result = run(
        &IntegrityRequest::everything("b", 1),
        &evidence(&[entry("e1", "5", "5")]),
        "run-1",
    );
    assert_eq!(result.achieved, Grade::Complete);
    assert!(matches!(
        result.outcomes[&Check::HashIntegrity],
        Status::Indeterminate(_)
    ));
}

#[test]
fn a_book_whose_stamps_verify_and_cover_the_journal_is_verified() {
    let mut found = evidence(&[entry("e1", "5", "5")]);
    found.chain = Some(ChainEvidence {
        valid: true,
        entries_checked: 1,
        problems: vec![],
    });
    found.periods = Some(vec![]);
    found.corrections = Some(vec![]);
    found.accounts = Some(vec![]);
    let result = run(&IntegrityRequest::everything("b", 1), &found, "run-2");
    assert_eq!(result.achieved, Grade::Verified, "{:?}", result.outcomes);
}

#[test]
fn an_unbalanced_entry_fails_and_the_trial_balance_is_not_run() {
    let result = run(
        &IntegrityRequest::everything("b", 1),
        &evidence(&[entry("e1", "5", "4")]),
        "run-3",
    );
    assert!(matches!(
        result.outcomes[&Check::JournalStructure],
        Status::Fail(_)
    ));
    assert!(matches!(
        result.outcomes[&Check::TrialBalance],
        Status::NotRun(_)
    ));
    assert_eq!(result.achieved, Grade::Partial);
    assert!(!result.findings.is_empty());
}

#[test]
fn another_books_run_checks_nothing() {
    let result = run(
        &IntegrityRequest::everything("other", 1),
        &evidence(&[entry("e1", "5", "5")]),
        "run-4",
    );
    assert_eq!(result.achieved, Grade::Unknown);
    assert!(result
        .outcomes
        .values()
        .all(|status| matches!(status, Status::NotRun(_))));
}
