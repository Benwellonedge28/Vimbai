//! A balance kept somewhere that differs from the one the journal gives: both figures and the exact difference, signed, whatever any
//! tolerance would call it. The kernel's own record of a discrepancy is used.

use vimbai_common::Money;
pub use vimbai_ledger_core::balance_integrity::discrepancy::{Cause, Discrepancy};

pub fn between(account: &str, currency: &str, expected: Money, kept: Money) -> Option<Discrepancy> {
    (expected != kept).then(|| Discrepancy {
        account: account.into(),
        currency: currency.into(),
        expected,
        kept,
        cause: Cause::Unknown,
    })
}

/// Whether a difference is inside a tolerance. The difference itself is never changed by the answer.
pub fn within(found: &Discrepancy, tolerance: &Money) -> bool {
    let difference = found.difference();
    let size = if difference.is_negative() {
        Money::zero().minus(&difference)
    } else {
        difference
    };
    size <= *tolerance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_negative_difference_stays_exact_whatever_the_tolerance() {
        let found = between(
            "1000",
            "",
            Money::parse("10").unwrap(),
            Money::parse("9.99").unwrap(),
        )
        .unwrap();
        assert_eq!(found.difference(), Money::parse("-0.01").unwrap());
        assert!(within(&found, &Money::parse("0.05").unwrap()));
        assert_eq!(found.difference(), Money::parse("-0.01").unwrap());
        assert!(between("1000", "", Money::zero(), Money::zero()).is_none());
    }
}
