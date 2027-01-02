//! The total change corrections made to each account, each correction counted once.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::Money;

use crate::corrections::adjustment_journal::deltas;
use crate::journal_read::journal_reader::JournalRecord;

pub fn total(corrections: &[&JournalRecord]) -> BTreeMap<String, Money> {
    let mut seen = BTreeSet::new();
    let mut found: BTreeMap<String, Money> = BTreeMap::new();
    for correction in corrections {
        if !seen.insert(correction.reference.id.as_str()) {
            continue;
        }
        for (account, amount) in deltas(correction) {
            let held = found.entry(account).or_insert_with(Money::zero);
            *held = held.plus(&amount);
        }
    }
    found
}
