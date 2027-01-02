//! What is left of an original after the corrections posted by a cut. A correction still waiting does not reduce it.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::corrections::adjustment_journal::deltas;
use crate::corrections::cumulative_effect::total;
use crate::journal_read::journal_reader::JournalRecord;

pub fn remaining(
    original: &JournalRecord,
    corrections: &[&JournalRecord],
) -> BTreeMap<String, Money> {
    let posted: Vec<&JournalRecord> = corrections
        .iter()
        .copied()
        .filter(|entry| entry.posted())
        .collect();
    let mut left = deltas(original);
    for (account, change) in total(&posted) {
        let held = left.entry(account).or_insert_with(Money::zero);
        *held = held.plus(&change);
    }
    left.retain(|_, amount| !amount.is_zero());
    left
}
