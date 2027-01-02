//! Equity on the statement: opening balances, movements by component and closing balances, with reserves and retained
//! earnings kept apart.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn closing(
    opening: &BTreeMap<&str, Money>,
    movements: &[(&str, Money)],
) -> BTreeMap<String, Money> {
    let mut balances: BTreeMap<String, Money> = opening
        .iter()
        .map(|(component, amount)| ((*component).to_owned(), amount.clone()))
        .collect();
    for (component, amount) in movements {
        let slot = balances
            .entry((*component).to_owned())
            .or_insert_with(Money::zero);
        *slot = slot.plus(amount);
    }
    balances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserves_and_retained_earnings_stay_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        let opening = BTreeMap::from([
            ("retained_earnings", money("300")),
            ("revaluation_reserve", money("50")),
        ]);
        let closing = closing(&opening, &[("retained_earnings", money("75"))]);
        assert_eq!(closing["retained_earnings"], money("375"));
        assert_eq!(closing["revaluation_reserve"], money("50"));
    }
}
