//! Named cases that went wrong elsewhere and must stay right: a lost reply is unknown, a missing opening is not zero, and the same total
//! on another account is not a match.

#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;

use support::amounts::money;
use vimbai_ledger_core::balance_integrity::opening_balance::{opening, Opening};
use vimbai_ledger_core::reconciliation_contracts::movement_evidence::match_movements;
use vimbai_ledger_core::transaction::outcome::Outcome;
use vimbai_ledger_core::transaction::transition_constraints::settle_unknown;

#[test]
fn a_lost_reply_stays_unknown_until_the_store_answers() {
    assert!(settle_unknown(false, None).is_err());
    assert_eq!(settle_unknown(true, None), Ok(Outcome::VerifiedNotApplied));
}

#[test]
fn a_missing_opening_is_not_zero() {
    let missing = Opening {
        account: "1000".into(),
        at_entry: 0,
        amount: None,
    };
    assert!(opening(&missing, 0).is_err());
}

#[test]
fn the_same_total_on_another_account_is_not_a_match() {
    let ours = BTreeMap::from([("cash".to_owned(), money("10"))]);
    let theirs = BTreeMap::from([("bank".to_owned(), money("10"))]);
    assert!(!match_movements(&ours, &theirs).matched());
}
