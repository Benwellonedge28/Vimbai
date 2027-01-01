//! Each account's balance in each currency, debits less credits, exactly. Currencies are never added together.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::identifiers::AccountId;
use crate::model::entry::Entry;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BalanceKey {
    pub account: AccountId,
    pub currency: String,
}

pub type Balances = BTreeMap<BalanceKey, Money>;

/// Adds the entries' movements to balances already held. An account that comes back to zero keeps its place, so zero and never moved
/// stay different.
pub fn add_entries<'a>(balances: &mut Balances, entries: impl IntoIterator<Item = &'a Entry>) {
    for entry in entries {
        for line in &entry.lines {
            let key = BalanceKey {
                account: line.account.clone(),
                currency: line.currency.clone(),
            };
            let held = balances.entry(key).or_insert_with(Money::zero);
            *held = held.plus(&line.debit).minus(&line.credit);
        }
    }
}

pub fn balances_of<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Balances {
    let mut found = Balances::new();
    add_entries(&mut found, entries);
    found
}
