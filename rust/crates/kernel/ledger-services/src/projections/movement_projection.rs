//! Movements by account, each line counted once by its entry and line number, corrections as their own rows.

use std::collections::BTreeSet;

use vimbai_common::Money;

use crate::journal_read::journal_reader::Journal;

pub fn movements(journal: &Journal) -> Vec<(String, u32, String, Money)> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for entry in &journal.posted {
        for line in &entry.lines {
            if seen.insert((entry.reference.id.clone(), line.ordinal)) {
                found.push((
                    entry.reference.id.clone(),
                    line.ordinal,
                    line.account.clone(),
                    line.debit.minus(&line.credit),
                ));
            }
        }
    }
    found
}
