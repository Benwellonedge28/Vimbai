//! Double entry across the public face: the order of lines does not change whether an entry balances, a line on both sides is refused,
//! and a short credit is refused.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::line;
use support::generators::ids;
use support::journals::{balanced_ten, short_by_one};
use vimbai_ledger_core::foundation::errors::LedgerError;
use vimbai_ledger_core::invariants::double_entry::check_double_entry;

#[test]
fn line_order_does_not_change_the_answer() {
    let mut entry = balanced_ten("b");
    assert!(check_double_entry(&entry).is_ok());
    entry.lines.reverse();
    assert!(check_double_entry(&entry).is_ok());
}

#[test]
fn a_line_on_both_sides_and_a_short_credit_are_refused() {
    let mut both = balanced_ten("b");
    both.lines[0] = line("1", "cash", "10", "10");
    assert!(matches!(
        check_double_entry(&both),
        Err(LedgerError::LineNotSingleSided { .. })
    ));
    assert!(matches!(
        check_double_entry(&short_by_one("b")),
        Err(LedgerError::Unbalanced { .. })
    ));
}

#[test]
fn generated_identities_repeat_for_a_seed() {
    assert_eq!(ids(7, 5), ids(7, 5));
    assert_ne!(ids(7, 5), ids(8, 5));
}
