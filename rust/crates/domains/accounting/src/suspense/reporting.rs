//! Reporting suspense: the open totals by currency, with age and how much has been investigated. No final allocation is
//! guessed; USD 10 investigated and EUR 7 unreviewed are separate subtotals.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn subtotals(items: &[(&str, bool, Money)]) -> BTreeMap<(String, &'static str), Money> {
    let mut out = BTreeMap::new();
    for (currency, investigated, amount) in items {
        let key = (
            (*currency).to_owned(),
            if *investigated {
                "investigated"
            } else {
                "unreviewed"
            },
        );
        let sum = out.remove(&key).unwrap_or_else(Money::zero).plus(amount);
        out.insert(key, sum);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currencies_and_statuses_stay_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = subtotals(&[("USD", true, money("10")), ("EUR", false, money("7"))]);
        assert_eq!(out.len(), 2);
    }
}
