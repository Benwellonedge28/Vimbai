//! Two periods side by side, each account's movement in both and the change, in one currency.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn compare(
    earlier: &BTreeMap<(String, String), Money>,
    later: &BTreeMap<(String, String), Money>,
) -> BTreeMap<(String, String), (Money, Money, Money)> {
    let mut found = BTreeMap::new();
    for key in earlier.keys().chain(later.keys()) {
        let one = earlier.get(key).cloned().unwrap_or_else(Money::zero);
        let two = later.get(key).cloned().unwrap_or_else(Money::zero);
        found.insert(key.clone(), (one.clone(), two.clone(), two.minus(&one)));
    }
    found
}
