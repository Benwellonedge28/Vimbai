//! Reversals across the public face: two lines of twenty-five taken back as one line of fifty is refused, though the totals agree.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::{line, sale};
use vimbai_ledger_core::corrections::reversal::full_reversal::check_full_reversal;

#[test]
fn two_twenty_fives_reversed_as_one_fifty_is_refused() {
    let mut original = sale("b", "e1", "op-1", "50");
    original.lines = vec![
        line("1", "cash", "25", "0"),
        line("2", "cash", "25", "0"),
        line("3", "sales", "0", "50"),
    ];
    let mut merged = sale("b", "r1", "op-r1", "50");
    merged.reverses = Some(original.id.clone());
    merged.lines = vec![line("1", "cash", "0", "50"), line("3", "sales", "50", "0")];
    assert!(check_full_reversal(&merged, std::slice::from_ref(&original)).is_err());
    let mut whole = merged.clone();
    whole.lines = vec![
        line("1", "cash", "0", "25"),
        line("2", "cash", "0", "25"),
        line("3", "sales", "50", "0"),
    ];
    assert!(check_full_reversal(&whole, &[original]).is_ok());
}
