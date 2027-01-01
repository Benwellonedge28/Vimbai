//! Balances by account and currency worked from the journal with the shared money arithmetic, to check a kept balance against.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::journal_read::journal_reader::Journal;

pub fn balances(journal: &Journal) -> BTreeMap<(String, String), Money> {
    let mut found: BTreeMap<(String, String), Money> = BTreeMap::new();
    for line in journal.posted.iter().flat_map(|entry| entry.lines.iter()) {
        let held = found
            .entry((line.account.clone(), line.currency.clone()))
            .or_insert_with(Money::zero);
        *held = held.plus(&line.debit).minus(&line.credit);
    }
    found
}
