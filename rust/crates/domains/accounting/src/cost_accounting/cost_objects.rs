//! Cost objects: products, jobs and services keyed by their source identity. Amounts with no object are kept as
//! unassigned.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn by_object(costs: &[(Option<&str>, Money)]) -> BTreeMap<String, Money> {
    let mut out = BTreeMap::new();
    for (object, amount) in costs {
        let key = object.unwrap_or("unassigned").to_owned();
        let sum = out.remove(&key).unwrap_or_else(Money::zero);
        out.insert(key, amount.plus(&sum));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_with_no_object_are_unassigned() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = by_object(&[(Some("job-1"), money("40")), (None, money("5"))]);
        assert_eq!(out.get("unassigned"), Some(&money("5")));
    }
}
