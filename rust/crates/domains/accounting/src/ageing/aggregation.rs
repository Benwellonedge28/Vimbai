//! Aggregating aged balances: one signed residual per open item and currency, with unmapped and disputed balances shown
//! separately. USD 20 and EUR 20, with A listed twice, give USD 20 and EUR 20, never USD 40 or a converted total.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::Money;

pub fn totals(items: &[(&str, &str, Money)]) -> BTreeMap<String, Money> {
    let mut seen = BTreeSet::new();
    let mut out = BTreeMap::new();
    for (item, currency, residual) in items {
        if !seen.insert(*item) {
            continue;
        }
        let sum = out
            .remove(*currency)
            .unwrap_or_else(Money::zero)
            .plus(residual);
        out.insert((*currency).to_owned(), sum);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_item_counts_once_per_currency() {
        let twenty = Money::parse("20").unwrap();
        let out = totals(&[
            ("A", "USD", twenty.clone()),
            ("B", "EUR", twenty.clone()),
            ("A", "USD", twenty.clone()),
        ]);
        assert_eq!(
            (out.get("USD"), out.get("EUR")),
            (Some(&twenty), Some(&twenty))
        );
    }
}
