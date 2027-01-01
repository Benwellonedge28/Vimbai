//! More than one posted entry for the same transaction. The same entry read twice is not counted.

use std::collections::BTreeMap;

use crate::financial_diagnostics::diagnostic_result::FamilyOutcome;
use crate::financial_diagnostics::finding::Finding;
use crate::financial_integrity::evidence::Evidence;

pub fn detect(evidence: &Evidence) -> FamilyOutcome {
    let mut by_transaction: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for entry in &evidence.journal.posted {
        if let Some(transaction) = entry.transaction.as_deref() {
            let held = by_transaction.entry(transaction).or_default();
            if !held.contains(&entry.reference.id) {
                held.push(entry.reference.id.clone());
            }
        }
    }
    FamilyOutcome::Ran(
        by_transaction
            .into_iter()
            .filter(|(_, entries)| entries.len() > 1)
            .map(|(transaction, entries)| {
                let seen = format!(
                    "transaction {transaction} has {} posted entries",
                    entries.len()
                );
                Finding::seen("duplicate_movements", entries, seen)
            })
            .collect(),
    )
}
