//! Reconciliation (DISTRIBUTED-RECONCILIATION): facts, the intents made from them and the ledger's receipts are
//! compared scope by scope, and differences become proposed adjustments, one per difference, however often the same
//! difference is reported.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub struct Reconciliation {
    proposed: BTreeSet<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Difference {
    IntentWithoutReceipt(String),
    ReceiptWithoutIntent(String),
}

/// Compare intents (operation to fact) with receipts (operation to receipt id).
pub fn compare(
    intents: &BTreeMap<String, String>,
    receipts: &BTreeMap<String, String>,
) -> Vec<Difference> {
    let mut found = Vec::new();
    for operation in intents.keys() {
        if !receipts.contains_key(operation) {
            found.push(Difference::IntentWithoutReceipt(operation.clone()));
        }
    }
    for operation in receipts.keys() {
        if !intents.contains_key(operation) {
            found.push(Difference::ReceiptWithoutIntent(operation.clone()));
        }
    }
    found
}

impl Reconciliation {
    /// Propose an adjustment for a difference once; a repeat delivery proposes nothing new.
    pub fn propose(&mut self, difference: &Difference) -> Option<String> {
        let key = format!("{difference:?}");
        self.proposed
            .insert(key.clone())
            .then(|| format!("adjust:{key}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_difference_is_adjusted_once() {
        let intents = BTreeMap::from([
            ("op-1".to_string(), "f1".to_string()),
            ("op-2".to_string(), "f2".to_string()),
        ]);
        let receipts = BTreeMap::from([
            ("op-1".to_string(), "r1".to_string()),
            ("op-9".to_string(), "r9".to_string()),
        ]);
        let differences = compare(&intents, &receipts);
        assert_eq!(differences.len(), 2);
        let mut reconciliation = Reconciliation::default();
        assert!(reconciliation.propose(&differences[0]).is_some());
        assert!(reconciliation.propose(&differences[0]).is_none());
    }
}
