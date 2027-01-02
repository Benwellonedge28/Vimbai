//! An adjustment: the change it makes to each account, with its reason. The original lines stay as they were in the history.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::journal_read::journal_reader::JournalRecord;

pub fn deltas(adjustment: &JournalRecord) -> BTreeMap<String, Money> {
    let mut found: BTreeMap<String, Money> = BTreeMap::new();
    for line in &adjustment.lines {
        let held = found
            .entry(line.account.clone())
            .or_insert_with(Money::zero);
        *held = held.plus(&line.debit).minus(&line.credit);
    }
    found
}
