//! A movement: an account moved by a signed amount in a money. Debits move up, credits down; the movement of an entry is the sum of its
//! lines' movements on each account and money.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::model::entry::Entry;

/// The movement on each (account, money) of an entry.
pub fn movements(entry: &Entry) -> BTreeMap<(String, String), Money> {
    let mut out: BTreeMap<(String, String), Money> = BTreeMap::new();
    for one in &entry.lines {
        let held = out
            .entry((one.account.to_string(), one.currency.clone()))
            .or_insert_with(Money::zero);
        *held = held.plus(&one.debit).minus(&one.credit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn two_lines_on_one_account_add_to_one_movement() {
        let one = entry(
            "b",
            "e",
            vec![
                line("1", "cash", "5", "0"),
                line("2", "cash", "3", "0"),
                line("3", "sales", "0", "8"),
            ],
        );
        let moved = movements(&one);
        assert_eq!(
            moved[&("cash".to_owned(), "USD".to_owned())],
            Money::parse("8").unwrap()
        );
        assert_eq!(
            moved[&("sales".to_owned(), "USD".to_owned())],
            Money::parse("-8").unwrap()
        );
    }
}
