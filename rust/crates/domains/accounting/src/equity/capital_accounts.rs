//! Capital accounts: contributed capital, retained earnings and other reserves are kept separate, by legal entity and
//! currency.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn balances(lines: &[(&str, &str, &str, Money)]) -> BTreeMap<(String, String, String), Money> {
    let mut out = BTreeMap::new();
    for (entity, currency, class, amount) in lines {
        let key = (
            (*entity).to_owned(),
            (*currency).to_owned(),
            (*class).to_owned(),
        );
        let sum = out.remove(&key).unwrap_or_else(Money::zero);
        out.insert(key, sum.plus(amount));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_are_never_merged() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = balances(&[
            ("co-a", "USD", "contributed", money("1000")),
            ("co-a", "USD", "retained", money("700")),
            ("co-b", "USD", "contributed", money("50")),
        ]);
        assert_eq!(out.len(), 3);
    }
}
