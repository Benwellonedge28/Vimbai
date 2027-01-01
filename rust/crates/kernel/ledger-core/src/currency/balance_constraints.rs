//! An entry with lines in several monies balances in each money on its own. Two monies are only linked by a stated rate, and that link is
//! a separate fact the caller names; equal figures in different monies never balance each other.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::model::line::Line;

/// Debits minus credits in each money.
pub fn by_currency(lines: &[Line]) -> BTreeMap<&str, Money> {
    let mut out: BTreeMap<&str, Money> = BTreeMap::new();
    for one in lines {
        let held = out.entry(one.currency.as_str()).or_insert_with(Money::zero);
        *held = held.plus(&one.debit).minus(&one.credit);
    }
    out
}

/// Every money balances on its own.
pub fn each_currency_balances(lines: &[Line]) -> Result<(), LedgerError> {
    for (currency, difference) in by_currency(lines) {
        if !difference.is_zero() {
            return Err(LedgerError::Unbalanced {
                currency: currency.to_owned(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::line;

    #[test]
    fn ten_dollars_against_ten_euros_does_not_balance() {
        let mut euros = line("2", "sales", "0", "10");
        euros.currency = "EUR".to_owned();
        let lines = [line("1", "cash", "10", "0"), euros];
        assert!(each_currency_balances(&lines).is_err());
        let balanced = [line("1", "cash", "10", "0"), line("2", "sales", "0", "10")];
        assert!(each_currency_balances(&balanced).is_ok());
    }
}
