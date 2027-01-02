//! Checking a posted batch as a whole: every member has a committed entry in the receipt, and the receipt holds nothing else.

use std::collections::BTreeSet;

use crate::posting::batch::model::Batch;
use crate::transaction::receipt::Receipt;

#[derive(Debug, PartialEq, Eq)]
pub enum BatchVerified {
    Whole,
    Missing(Vec<String>),
    Extra(Vec<String>),
}

pub fn verify_batch(batch: &Batch, receipt: &Receipt) -> BatchVerified {
    let wanted: BTreeSet<&String> = batch.members.iter().collect();
    let got: BTreeSet<&String> = receipt.entries.iter().collect();
    let missing: Vec<String> = wanted.difference(&got).map(|one| (*one).clone()).collect();
    if !missing.is_empty() {
        return BatchVerified::Missing(missing);
    }
    let extra: Vec<String> = got.difference(&wanted).map(|one| (*one).clone()).collect();
    if extra.is_empty() {
        BatchVerified::Whole
    } else {
        BatchVerified::Extra(extra)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_for_part_of_a_batch_or_more_than_it_is_named() {
        let batch = Batch {
            id: "bt".into(),
            members: vec!["e1".into(), "e2".into()],
            source_edition: 1,
        };
        let receipt = |entries: &[&str]| Receipt {
            operation: "op".into(),
            entries: entries.iter().map(|one| (*one).to_owned()).collect(),
            position: 1,
        };
        assert_eq!(
            verify_batch(&batch, &receipt(&["e1", "e2"])),
            BatchVerified::Whole
        );
        assert_eq!(
            verify_batch(&batch, &receipt(&["e1"])),
            BatchVerified::Missing(vec!["e2".into()])
        );
        assert_eq!(
            verify_batch(&batch, &receipt(&["e1", "e2", "e3"])),
            BatchVerified::Extra(vec!["e3".into()])
        );
    }
}
