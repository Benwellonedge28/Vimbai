//! Historical balances in a migration: opening and closing totals are reconciled by account, currency and period. Totals
//! never stand in for where the lines came from, and USD and EUR balances that happen to be equal stay separate.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn by_key(rows: &[(&str, &str, &str, Money)]) -> BTreeMap<(String, String, String), Money> {
    rows.iter().fold(
        BTreeMap::new(),
        |mut out, (account, currency, period, amount)| {
            let key = (
                (*account).to_owned(),
                (*currency).to_owned(),
                (*period).to_owned(),
            );
            let sum = out.remove(&key).unwrap_or_else(Money::zero).plus(amount);
            out.insert(key, sum);
            out
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_amounts_in_two_currencies_stay_two() {
        let ten = Money::parse("10").unwrap();
        assert_eq!(
            by_key(&[
                ("cash", "USD", "2025", ten.clone()),
                ("cash", "EUR", "2025", ten)
            ])
            .len(),
            2
        );
    }
}
