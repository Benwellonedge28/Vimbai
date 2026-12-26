//! One total for each key, such as each customer.

use std::collections::BTreeMap;

use super::Measure;
use crate::errors::CommonError;
use crate::validation::WorkBudget;

/// The totals, always listed in the order of their keys. Use a typed key such as an identifier: two customers may have one name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyedTotals<K, U>(BTreeMap<K, Measure<U>>);

impl<K: Ord, U: Clone + PartialEq> Default for KeyedTotals<K, U> {
    fn default() -> Self {
        KeyedTotals(BTreeMap::new())
    }
}

impl<K: Ord, U: Clone + PartialEq> KeyedTotals<K, U> {
    /// A key has one unit, that of its first value. For balances in several currencies make the currency part of the key.
    pub fn add(
        &mut self,
        key: K,
        value: &Measure<U>,
        budget: &mut WorkBudget,
    ) -> Result<(), CommonError> {
        let total = match self.0.get(&key) {
            Some(total) => total.plus(value, budget)?,
            None => value.clone(),
        };
        self.0.insert(key, total);
        Ok(())
    }

    /// `None` when nothing was ever added, which is not the same as a total of zero.
    pub fn get(&self, key: &K) -> Option<&Measure<U>> {
        self.0.get(key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &Measure<U>)> {
        self.0.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::super::sum::tests::{budget, usd};
    use super::*;

    #[test]
    fn each_key_has_its_own_total_in_one_unit() {
        let mut totals = KeyedTotals::default();
        for (key, value) in [("b", "5"), ("a", "1"), ("b", "-5")] {
            totals
                .add(key, &usd(value), &mut budget())
                .expect("dollars");
        }
        let keys: Vec<_> = totals.iter().map(|(key, _)| *key).collect();
        assert_eq!(keys, ["a", "b"]);
        assert_eq!(totals.get(&"b"), Some(&usd("0")));
        assert_eq!(totals.get(&"c"), None);
        let euro = Measure::new(usd("1").value, "EUR");
        assert!(totals.add("a", &euro, &mut budget()).is_err());
        assert_eq!(totals.get(&"a"), Some(&usd("1")));
    }
}
