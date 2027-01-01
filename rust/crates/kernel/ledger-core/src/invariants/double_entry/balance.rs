//! In each currency the debits equal the credits, exactly. Currencies are never added together.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

pub fn check(entry: &Entry) -> Result<(), LedgerError> {
    let mut by_currency: BTreeMap<&str, Money> = BTreeMap::new();
    for one in &entry.lines {
        let held = by_currency
            .entry(one.currency.as_str())
            .or_insert_with(Money::zero);
        *held = held.plus(&one.debit).minus(&one.credit);
    }
    match by_currency.into_iter().find(|(_, left)| !left.is_zero()) {
        Some((currency, _)) => Err(LedgerError::Unbalanced {
            currency: currency.to_owned(),
        }),
        None => Ok(()),
    }
}
