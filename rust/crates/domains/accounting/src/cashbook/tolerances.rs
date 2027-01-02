//! Cash tolerances: versioned rules per currency. A tolerance never changes an exact ledger amount to force a
//! reconciliation.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn threshold<'a>(
    rules: &'a BTreeMap<(&'a str, u32), Money>,
    currency: &'a str,
    version: u32,
) -> Option<&'a Money> {
    rules.get(&(currency, version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_are_per_currency_and_version() {
        let rules = BTreeMap::from([
            (("USD", 1), Money::parse("0.10").unwrap()),
            (("ZWG", 1), Money::parse("2").unwrap()),
        ]);
        assert_eq!(
            threshold(&rules, "ZWG", 1),
            Some(&Money::parse("2").unwrap())
        );
        assert_eq!(threshold(&rules, "USD", 2), None);
    }
}
