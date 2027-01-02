//! Whether an entry is the whole, exact mirror of the one it names: same Book, same accounts, currencies and dimensions, every line
//! with debit and credit swapped, as many times as the original has it, and no reversal before it.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::corrections::reversal::partial_reversal::partial_reversal;
use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

type Key = (String, String, String, String, Vec<(String, String)>);

fn key(
    account: &str,
    currency: &str,
    debit: &Money,
    credit: &Money,
    dimensions: &BTreeMap<String, String>,
) -> Key {
    (
        account.to_owned(),
        currency.to_owned(),
        debit.to_fixed(6),
        credit.to_fixed(6),
        dimensions
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    )
}

fn total(entry: &Entry) -> BTreeMap<&str, Money> {
    let mut found: BTreeMap<&str, Money> = BTreeMap::new();
    for one in &entry.lines {
        let held = found
            .entry(one.currency.as_str())
            .or_insert_with(Money::zero);
        *held = held.plus(&one.debit);
    }
    found
}

/// `held` is every entry already posted in the Book, the original among them.
pub fn check_full_reversal(reversal: &Entry, held: &[Entry]) -> Result<(), LedgerError> {
    let Some(named) = &reversal.reverses else {
        return Err(LedgerError::ReversalMismatch(
            "it names no entry".to_owned(),
        ));
    };
    let original =
        held.iter()
            .find(|one| &one.id == named)
            .ok_or_else(|| LedgerError::UnknownOriginal {
                entry: named.to_string(),
            })?;
    reversal.scope.require(&original.scope)?;
    if held
        .iter()
        .any(|one| one.reverses.as_ref() == Some(named) && one.id != reversal.id)
    {
        return Err(LedgerError::AlreadyReversed {
            entry: named.to_string(),
        });
    }
    let mut wanted: BTreeMap<Key, usize> = BTreeMap::new();
    for one in &original.lines {
        let (account, currency, debit, credit, dimensions) = one.mirrored();
        *wanted
            .entry(key(
                account.as_str(),
                &currency,
                &debit,
                &credit,
                dimensions,
            ))
            .or_default() += 1;
    }
    let mut given: BTreeMap<Key, usize> = BTreeMap::new();
    for one in &reversal.lines {
        *given
            .entry(key(
                one.account.as_str(),
                &one.currency,
                &one.debit,
                &one.credit,
                &one.dimensions,
            ))
            .or_default() += 1;
    }
    if wanted == given {
        return Ok(());
    }
    let (before, after) = (total(original), total(reversal));
    let smaller = after
        .iter()
        .all(|(currency, amount)| before.get(currency).is_some_and(|whole| amount <= whole))
        && after
            .iter()
            .any(|(currency, amount)| before.get(currency).is_some_and(|whole| amount < whole));
    if smaller {
        return partial_reversal();
    }
    Err(LedgerError::ReversalMismatch(
        "an account, currency, dimension, amount or the number of lines differs from the original"
            .to_owned(),
    ))
}
