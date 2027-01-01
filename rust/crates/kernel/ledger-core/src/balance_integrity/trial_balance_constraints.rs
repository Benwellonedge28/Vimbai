//! A trial balance: over all accounts, debits equal credits in each currency. A list filtered to some accounts will not balance, and
//! that says nothing about the ledger; only a complete list is judged.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::balance_integrity::running_balance::Balances;

#[derive(Debug, PartialEq, Eq)]
pub enum TrialBalance {
    Balances,
    Off(BTreeMap<String, Money>),
    Filtered,
}

pub fn trial_balance(balances: &Balances, complete: bool) -> TrialBalance {
    if !complete {
        return TrialBalance::Filtered;
    }
    let mut net: BTreeMap<String, Money> = BTreeMap::new();
    for (key, amount) in balances {
        let sum = net.entry(key.currency.clone()).or_insert_with(Money::zero);
        *sum = sum.plus(amount);
    }
    net.retain(|_, amount| !amount.is_zero());
    if net.is_empty() {
        TrialBalance::Balances
    } else {
        TrialBalance::Off(net)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::balance_integrity::running_balance::balances_of;
    use crate::tests::{entry, line};

    #[test]
    fn a_complete_ledger_balances_and_a_filtered_one_is_not_judged() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let all = balances_of([&one]);
        assert_eq!(trial_balance(&all, true), TrialBalance::Balances);
        let mut some = all.clone();
        some.retain(|key, _| key.account.as_str() == "cash");
        assert_eq!(trial_balance(&some, false), TrialBalance::Filtered);
        assert!(matches!(trial_balance(&some, true), TrialBalance::Off(_)));
    }
}
