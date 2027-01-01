//! Money across the public face: a very large amount with six places survives being read and written, and zero, nothing and a
//! millionth are three different answers.

#![forbid(unsafe_code)]

mod support;

use support::amounts::money;
use vimbai_common::Money;
use vimbai_ledger_core::monetary::conservation::{conserved, Conserved};
use vimbai_ledger_core::monetary::exact_totals::exact_total;

#[test]
fn a_twenty_one_digit_amount_survives_the_round_trip() {
    let big = money("123456789012345678901.550001");
    assert_eq!(money(&big.to_fixed(6)), big);
    assert_eq!(big.to_fixed(6), "123456789012345678901.550001");
}

#[test]
fn zero_nothing_and_a_millionth_are_different() {
    assert_eq!(exact_total(&[], true), Some(Money::zero()));
    assert_eq!(exact_total(&[money("1")], false), None);
    assert_eq!(
        conserved(&money("1"), &[money("0.999999")]),
        Conserved::Residual(money("0.000001"))
    );
}
