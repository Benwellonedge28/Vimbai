//! Aggregating expenses: Accounting qualifies what an expense means, when it is recognised and its period; it does not
//! recompute cost. The source, the residual and the exact amounts are kept.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn by_period(expenses: &[(&str, Money)]) -> BTreeMap<String, Money> {
    let mut out = BTreeMap::new();
    for (period, amount) in expenses {
        let sum = out.remove(*period).unwrap_or_else(Money::zero);
        out.insert((*period).to_owned(), sum.plus(amount));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expenses_are_grouped_by_their_period() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = by_period(&[
            ("2027-01", money("10")),
            ("2027-02", money("4")),
            ("2027-01", money("5")),
        ]);
        assert_eq!(out.get("2027-01"), Some(&money("15")));
    }
}
