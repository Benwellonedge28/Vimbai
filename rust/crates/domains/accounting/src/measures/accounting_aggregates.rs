//! Accounting aggregates as measures: qualified rows grouped by the declared cut and currency. Currencies and bases are
//! never mixed; USD 5 at C1, USD 10 at C2 and EUR 8 at C1 are three groups.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn grouped(rows: &[(&str, &str, Money)]) -> BTreeMap<(String, String), Money> {
    let mut out = BTreeMap::new();
    for (cut, currency, amount) in rows {
        let key = ((*cut).to_owned(), (*currency).to_owned());
        let sum = out.remove(&key).unwrap_or_else(Money::zero).plus(amount);
        out.insert(key, sum);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_and_currencies_are_separate_groups() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            grouped(&[
                ("C1", "USD", money("5")),
                ("C2", "USD", money("10")),
                ("C1", "EUR", money("8"))
            ])
            .len(),
            3
        );
    }
}
