//! Checking one transaction whole: every entry it made is in the receipt, every entry is in its Book, and the content matches the
//! request. It reads; it runs nothing.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::model::entry::Entry;
use crate::transaction::idempotency::payload_binding::same_payload;
use crate::transaction::receipt::{missing_from, Receipt};

pub fn verify_transaction(
    receipt: &Receipt,
    entries: &[Entry],
    requested: &[Digest],
    budget: &mut WorkBudget,
) -> Result<(), LedgerError> {
    let ids: Vec<String> = entries.iter().map(|one| one.id.to_string()).collect();
    if let Some(missing) = missing_from(receipt, &ids).first() {
        return Err(LedgerError::UnknownOriginal {
            entry: missing.clone(),
        });
    }
    if entries.len() != requested.len() {
        return Err(LedgerError::CoverageMismatch);
    }
    for (entry, wanted) in entries.iter().zip(requested) {
        if !same_payload(wanted, entry, budget)? {
            return Err(LedgerError::ConflictingRepeat {
                operation: receipt.operation.clone(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, entry, line};
    use crate::transaction::idempotency::duplicate_equivalence::content_digest;

    #[test]
    fn a_receipt_missing_an_entry_or_content_that_changed_fails() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let wanted = content_digest(&one, &mut budget()).unwrap();
        let receipt = Receipt {
            operation: "op".into(),
            entries: vec!["e1".into()],
            position: 9,
        };
        assert!(verify_transaction(
            &receipt,
            std::slice::from_ref(&one),
            &[wanted],
            &mut budget()
        )
        .is_ok());
        let empty = Receipt {
            entries: Vec::new(),
            ..receipt.clone()
        };
        assert!(
            verify_transaction(&empty, std::slice::from_ref(&one), &[wanted], &mut budget())
                .is_err()
        );
        let changed = entry(
            "b",
            "e1",
            vec![line("1", "cash", "6", "0"), line("2", "sales", "0", "6")],
        );
        assert!(verify_transaction(&receipt, &[changed], &[wanted], &mut budget()).is_err());
    }
}
