//! Reconciliation across the public face: two sets that both total ten but hold different records disagree, and the difference is shown
//! without touching either side.

#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;

use support::amounts::money;
use vimbai_ledger_core::reconciliation_contracts::movement_evidence::match_movements;

#[test]
fn equal_totals_over_different_records_disagree() {
    let a = BTreeMap::from([("X1".to_owned(), money("5")), ("X2".to_owned(), money("5"))]);
    let b = BTreeMap::from([("X1".to_owned(), money("5")), ("X3".to_owned(), money("5"))]);
    let before = (a.clone(), b.clone());
    let result = match_movements(&a, &b);
    assert!(!result.matched());
    assert_eq!(result.only_ours, vec!["X2".to_owned()]);
    assert_eq!(result.only_theirs, vec!["X3".to_owned()]);
    assert_eq!((a, b), before);
}
