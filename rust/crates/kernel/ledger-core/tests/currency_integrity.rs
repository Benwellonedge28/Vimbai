//! Currencies across the public face: twenty dollars and twenty euros are not equal money, and no rate is made up to compare them.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::{line, sale};
use vimbai_ledger_core::currency::verification::verify_money;
use vimbai_ledger_core::validation::financial::conservation::unconserved;

#[test]
fn twenty_dollars_against_twenty_euros_is_two_currencies_not_a_balance() {
    let mut entry = sale("b", "e1", "op-1", "20");
    let mut euros = line("2", "sales", "0", "20");
    euros.currency = "EUR".into();
    entry.lines[1] = euros;
    assert!(verify_money(&entry).is_err());
    let left = unconserved(&entry);
    assert_eq!(left.len(), 2);
    assert_eq!(left["USD"].to_fixed(6), "20.000000");
    assert_eq!(left["EUR"].to_fixed(6), "-20.000000");
}
