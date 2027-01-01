//! Storage across the public face: after an interrupted write, an entry with its result is committed, neither is not applied, and half of
//! one is unknown.

#![forbid(unsafe_code)]

use vimbai_ledger_core::persistence_contracts::verification::after_interruption;
use vimbai_ledger_core::transaction::outcome::Outcome;

#[test]
fn half_a_write_after_a_restart_is_unknown() {
    assert!(matches!(
        after_interruption(Some(true), Some(true), "r-1"),
        Outcome::VerifiedCommitted { .. }
    ));
    assert_eq!(
        after_interruption(Some(false), Some(false), "r-1"),
        Outcome::VerifiedNotApplied
    );
    assert_eq!(
        after_interruption(Some(true), Some(false), "r-1"),
        Outcome::Unknown
    );
}
