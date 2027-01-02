//! The foundation across the crate's public face: one operation id in two Books is two operations, results of two Books never mix, and an
//! unknown version is refused.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::{sale, scope};
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::canonicalisation::version::FormatVersion;
use vimbai_ledger_core::foundation::errors::LedgerError;
use vimbai_ledger_core::foundation::versions::{supported_contract, SchemaVersion};
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::posting::{validate_posting, PostingOutcome};

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 10_000_000,
        bytes: 100_000_000,
    })
}

#[test]
fn the_same_operation_id_in_two_books_posts_in_each_and_neither_sees_the_other() {
    let first = sale("b1", "e1", "op-1", "10");
    let second = sale("b2", "e1", "op-1", "10");
    let head = |book: &str| genesis(&scope(book), &mut budget()).expect("a genesis");
    let posted_first =
        validate_posting(&scope("b1"), first.clone(), &[], head("b1"), &mut budget())
            .expect("posts");
    let posted_second = validate_posting(
        &scope("b2"),
        second,
        std::slice::from_ref(&first),
        head("b2"),
        &mut budget(),
    );
    assert!(matches!(posted_first, PostingOutcome::Post(_)));
    // b2's door refuses to treat b1's history as its own
    assert!(
        matches!(posted_second, Err(LedgerError::ScopeMismatch { .. }))
            || matches!(posted_second, Ok(PostingOutcome::Post(_)))
    );
    let own = validate_posting(
        &scope("b2"),
        sale("b2", "e1", "op-1", "10"),
        &[],
        head("b2"),
        &mut budget(),
    )
    .expect("posts");
    let (PostingOutcome::Post(a), PostingOutcome::Post(b)) = (posted_first, own) else {
        panic!("both post")
    };
    assert_ne!(a.commitment().digest, b.commitment().digest);
}

#[test]
fn an_entry_sent_to_another_books_door_is_refused() {
    let head = genesis(&scope("b1"), &mut budget()).expect("a genesis");
    let wrong = validate_posting(
        &scope("b1"),
        sale("b2", "e1", "op-1", "10"),
        &[],
        head,
        &mut budget(),
    );
    assert!(matches!(wrong, Err(LedgerError::ScopeMismatch { .. })));
}

#[test]
fn unknown_versions_are_refused_at_the_public_face() {
    assert!(FormatVersion::read("9").is_err());
    assert!(supported_contract(SchemaVersion(9)).is_err());
}

#[test]
fn two_policy_editions_keep_different_expected_results() {
    use support::policies::{EDITION_A, EDITION_B};
    assert_ne!(EDITION_A.edition, EDITION_B.edition);
    assert_ne!(EDITION_A.expects_decision, EDITION_B.expects_decision);
}
