//! A subsidiary ledger's totals by currency: every member added on the control account's side. Members in other currencies are never
//! added into one total.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::subsidiary_ledgers::reader::Member;

pub fn totals(members: &[Member]) -> BTreeMap<String, Money> {
    let mut found: BTreeMap<String, Money> = BTreeMap::new();
    for (currency, amount) in members.iter().flat_map(|member| member.balances.iter()) {
        let held = found.entry(currency.clone()).or_insert_with(Money::zero);
        *held = held.plus(amount);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_currencies_give_two_totals() {
        let member = |id: &str, currency: &str, amount: &str| Member {
            id: id.into(),
            name: id.into(),
            control_account: "1100".into(),
            balances: [(currency.to_owned(), Money::parse(amount).unwrap())].into(),
        };
        let found = totals(&[
            member("a", "USD", "5"),
            member("b", "USD", "2"),
            member("c", "ZAR", "9"),
        ]);
        assert_eq!(found["USD"], Money::parse("7").unwrap());
        assert_eq!(found["ZAR"], Money::parse("9").unwrap());
    }
}
