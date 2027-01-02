//! How a control account and its members differ: the signed difference by currency, and separately the members that are missing or
//! unknown. A cause is never guessed from the figures, and nothing is posted to clear it.

use std::collections::BTreeMap;

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// Control less members, by currency.
    pub by_currency: BTreeMap<String, Money>,
    pub unmapped_members: Vec<String>,
}

pub fn between(
    control: &BTreeMap<String, Money>,
    members: &BTreeMap<String, Money>,
    unmapped: Vec<String>,
) -> Difference {
    let mut by_currency = BTreeMap::new();
    for currency in control.keys().chain(members.keys()) {
        let left = control.get(currency).cloned().unwrap_or_else(Money::zero);
        let right = members.get(currency).cloned().unwrap_or_else(Money::zero);
        let difference = left.minus(&right);
        if !difference.is_zero() {
            by_currency.insert(currency.clone(), difference);
        }
    }
    Difference {
        by_currency,
        unmapped_members: unmapped,
    }
}
