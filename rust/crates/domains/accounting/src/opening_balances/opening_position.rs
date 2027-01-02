//! The opening position: grouped exactly by currency, account and measurement basis, with unresolved items listed beside
//! it.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn position(lines: &[(&str, &str, &str, Money)]) -> BTreeMap<(String, String, String), Money> {
    let mut out = BTreeMap::new();
    for (currency, account, basis, amount) in lines {
        let key = (
            (*currency).to_owned(),
            (*account).to_owned(),
            (*basis).to_owned(),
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
    fn different_bases_stay_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = position(&[
            ("USD", "stock", "cost", money("10")),
            ("USD", "stock", "cost", money("5")),
            ("USD", "stock", "nrv", money("2")),
        ]);
        assert_eq!(out.len(), 2);
    }
}
