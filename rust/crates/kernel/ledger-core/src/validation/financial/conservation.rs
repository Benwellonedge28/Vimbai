//! Each currency in an entry nets to exactly zero. Currencies are checked apart; a surplus in one never covers a shortfall in another.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::model::entry::Entry;

/// The currencies that do not net to zero, with what is left over.
pub fn unconserved(entry: &Entry) -> BTreeMap<String, Money> {
    let mut net: BTreeMap<String, Money> = BTreeMap::new();
    for one in &entry.lines {
        let held = net.entry(one.currency.clone()).or_insert_with(Money::zero);
        *held = held.plus(&one.debit).minus(&one.credit);
    }
    net.retain(|_, left| !left.is_zero());
    net
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_dollar_surplus_does_not_cover_a_euro_shortfall() {
        let mut euro = line("3", "fees", "0", "1");
        euro.currency = "EUR".into();
        let one = entry(
            "b",
            "e",
            vec![
                line("1", "cash", "6", "0"),
                line("2", "sales", "0", "5"),
                euro,
            ],
        );
        let left = unconserved(&one);
        assert_eq!(left.get("USD"), Some(&Money::parse("1").unwrap()));
        assert_eq!(left.get("EUR"), Some(&Money::parse("-1").unwrap()));
    }
}
