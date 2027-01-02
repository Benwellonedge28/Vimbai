//! Debits less credits, or the reverse, on the account's own side, applied once.

use vimbai_common::Money;

use crate::balances::credit_total::credits;
use crate::balances::debit_total::debits;
use crate::ledger_read::ledger_entry::LedgerLine;

pub fn net(lines: &[&LedgerLine], currency: &str, debit_normal: bool) -> Money {
    let (debit, credit) = (debits(lines, currency), credits(lines, currency));
    if debit_normal {
        debit.minus(&credit)
    } else {
        credit.minus(&debit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(debit: &str, credit: &str, currency: &str) -> LedgerLine {
        LedgerLine {
            entry: "e".into(),
            line: 1,
            effective: String::new(),
            account: "1".into(),
            currency: currency.into(),
            debit: Money::parse(debit).unwrap(),
            credit: Money::parse(credit).unwrap(),
            description: String::new(),
        }
    }

    #[test]
    fn the_side_is_applied_once_and_currencies_are_never_added() {
        let (a, b, c) = (
            line("10", "0", "USD"),
            line("0", "4", "USD"),
            line("100", "0", "ZAR"),
        );
        let lines = [&a, &b, &c];
        assert_eq!(net(&lines, "USD", true), Money::parse("6").unwrap());
        assert_eq!(net(&lines, "USD", false), Money::parse("-6").unwrap());
        assert_eq!(net(&lines, "ZAR", true), Money::parse("100").unwrap());
    }
}
