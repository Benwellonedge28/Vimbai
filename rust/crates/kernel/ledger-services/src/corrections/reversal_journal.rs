//! A reversal is a posted entry that mirrors every line of the original, by the ledger kernel's rule. Changing a status is not a
//! reversal.

use vimbai_ledger_core::reversal::{check_reversal, AccountMovement, ReversalCheck};

use crate::journal_read::journal_reader::JournalRecord;

fn movements(entry: &JournalRecord) -> Vec<AccountMovement> {
    let mut by_account: std::collections::BTreeMap<&str, AccountMovement> =
        std::collections::BTreeMap::new();
    for line in &entry.lines {
        let held = by_account
            .entry(line.account.as_str())
            .or_insert_with(|| AccountMovement {
                account: line.account.clone(),
                debit: vimbai_common::Money::zero(),
                credit: vimbai_common::Money::zero(),
            });
        held.debit = held.debit.plus(&line.debit);
        held.credit = held.credit.plus(&line.credit);
    }
    by_account.into_values().collect()
}

pub fn check(original: &JournalRecord, reversal: &JournalRecord) -> ReversalCheck {
    check_reversal(&movements(original), &movements(reversal))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn only_a_whole_mirror_is_a_reversal() {
        let line = |account: &str, debit: &str, credit: &str| json!({"account_number": account, "debit": debit, "credit": credit});
        let rows = [
            json!({"id": "o", "status": "posted", "lines": [line("1000", "5", "0"), line("4000", "0", "5")]}),
            json!({"id": "r", "status": "posted", "lines": [line("1000", "0", "5"), line("4000", "5", "0")]}),
            json!({"id": "p", "status": "posted", "lines": [line("1000", "0", "2"), line("4000", "2", "0")]}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let entry = |id: &str| {
            journal
                .posted
                .iter()
                .find(|one| one.reference.id == id)
                .unwrap()
        };
        assert!(check(entry("o"), entry("r")).valid);
        assert!(!check(entry("o"), entry("p")).valid);
    }
}
