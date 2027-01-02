//! Checkpoints across the public face: a history with its last entry missing is caught, a checkpoint from another Book is refused, and
//! equal totals in two Books are not the same total.

#![forbid(unsafe_code)]

mod support;

use support::amounts::money;
use support::assertions::same_total_in_same_book;
use support::checkpoints::{at, budget, three_sales};
use support::fixtures::scope;
use vimbai_ledger_core::integrity::checkpoints::{verify_checkpoint, CheckpointResult};

#[test]
fn a_shortened_history_and_another_books_checkpoint_are_caught() {
    let history = three_sales("b");
    let mark = at("b", 3, &history);
    assert_eq!(
        verify_checkpoint(&scope("b"), &mark, None, &history, &mut budget()),
        Ok(CheckpointResult::MatchesUntrusted {
            covered: 3,
            not_covered: 0
        })
    );
    assert_eq!(
        verify_checkpoint(&scope("b"), &mark, None, &history[..2], &mut budget()),
        Ok(CheckpointResult::HistoryTooShort { held: 2, needed: 3 })
    );
    let other = three_sales("c");
    assert!(verify_checkpoint(
        &scope("b"),
        &at("c", 3, &other),
        None,
        &history,
        &mut budget()
    )
    .is_err());
}

#[test]
fn equal_totals_in_two_books_are_not_the_same_total() {
    let ten = money("10");
    assert!(same_total_in_same_book(
        (&scope("b"), &ten),
        (&scope("b"), &ten)
    ));
    assert!(!same_total_in_same_book(
        (&scope("b"), &ten),
        (&scope("c"), &ten)
    ));
}
