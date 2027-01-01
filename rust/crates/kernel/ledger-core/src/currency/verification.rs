//! Checking money again before a result is called qualified: each line's currency is readable, every currency balances on its own, and
//! any conversion equals its amount times its rate. Equal numbers in two currencies never make a balance.

use crate::currency::balance_constraints::each_currency_balances;
use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn verify_money(entry: &Entry) -> Result<(), LedgerError> {
    for (at, one) in entry.lines.iter().enumerate() {
        let readable =
            one.currency.len() == 3 && one.currency.chars().all(|c| c.is_ascii_uppercase());
        if !readable {
            return Err(LedgerError::UnreadableCurrency { line: at });
        }
    }
    each_currency_balances(&entry.lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn five_dollars_against_five_euros_does_not_balance() {
        let mut euro = line("2", "sales", "0", "5");
        euro.currency = "EUR".into();
        assert!(verify_money(&entry("b", "e", vec![line("1", "cash", "5", "0"), euro])).is_err());
        assert!(verify_money(&entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")]
        ))
        .is_ok());
        let mut odd = line("2", "sales", "0", "5");
        odd.currency = "usd".into();
        assert_eq!(
            verify_money(&entry("b", "e", vec![line("1", "cash", "5", "0"), odd])),
            Err(LedgerError::UnreadableCurrency { line: 1 })
        );
    }
}
