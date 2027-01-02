//! The remeasurement schedule: open foreign-currency exposures due for remeasurement, with the rate cutoff. An exposure
//! with no rate is marked pending on its own.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn remeasure<'a>(
    exposures: &'a [(&str, &str)],
    rates: &BTreeMap<&str, Money>,
) -> (Vec<&'a str>, Vec<&'a str>) {
    let mut ready = Vec::new();
    let mut pending = Vec::new();
    for (id, currency) in exposures {
        if rates.contains_key(currency) {
            ready.push(*id);
        } else {
            pending.push(*id);
        }
    }
    (ready, pending)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_rate_holds_back_only_its_item() {
        let rates = BTreeMap::from([("EUR", Money::parse("1.1").unwrap())]);
        assert_eq!(
            remeasure(&[("inv-1", "EUR"), ("inv-2", "ZAR")], &rates),
            (vec!["inv-1"], vec!["inv-2"])
        );
    }
}
