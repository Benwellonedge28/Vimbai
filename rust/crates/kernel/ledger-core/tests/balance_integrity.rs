//! Balances across the public face: the same movements from a known zero opening give a closing, and from an unknown opening give none.

#![forbid(unsafe_code)]

mod support;

use support::amounts::money;
use vimbai_ledger_core::balance_integrity::closing_balance::{check_closing, Closing};
use vimbai_ledger_core::balance_integrity::opening_balance::{opening, Opening};

#[test]
fn only_a_known_opening_gives_a_checked_closing() {
    let movements = [money("5")];
    let known = Opening {
        account: "1000".into(),
        at_entry: 0,
        amount: Some(money("0")),
    };
    let start = opening(&known, 0).expect("a known opening");
    assert_eq!(
        check_closing(start, &movements, &money("5"), true, true),
        Closing::Agrees
    );
    let unknown = Opening {
        amount: None,
        ..known
    };
    assert!(opening(&unknown, 0).is_err());
}

#[test]
fn a_snapshot_taken_earlier_does_not_hold_the_later_sale() {
    let (a, b) = support::snapshots::a_and_b("b");
    assert!(!a.covered().iter().any(|id| id.as_str() == "snap-2"));
    assert!(b.covered().iter().any(|id| id.as_str() == "snap-2"));
}
