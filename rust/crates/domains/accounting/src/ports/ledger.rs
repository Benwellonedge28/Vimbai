//! The ledger port: submit a stable candidate and read back the owner's effect and receipt, through Ledger Services.

use super::Reply;

pub trait Ledger {
    fn submit(&mut self, operation: &str, candidate_digest: &str) -> Reply<()>;
    fn receipt(&self, operation: &str) -> Reply<String>;
}

/// After a submit, the outcome counts only once the receipt is read back.
pub fn committed(ledger: &impl Ledger, operation: &str) -> Option<String> {
    match ledger.receipt(operation) {
        Reply::Done(receipt) => Some(receipt),
        Reply::Pending | Reply::Unavailable { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Fake {
        accepted: BTreeMap<String, String>,
        receipts: BTreeMap<String, String>,
    }

    impl Ledger for Fake {
        fn submit(&mut self, operation: &str, candidate_digest: &str) -> Reply<()> {
            self.accepted
                .insert(operation.into(), candidate_digest.into());
            Reply::Pending
        }
        fn receipt(&self, operation: &str) -> Reply<String> {
            self.receipts
                .get(operation)
                .map_or(Reply::Pending, |receipt| Reply::Done(receipt.clone()))
        }
    }

    #[test]
    fn transport_success_is_not_commitment() {
        let mut ledger = Fake::default();
        assert_eq!(ledger.submit("op-1", "d1"), Reply::Pending);
        assert_eq!(committed(&ledger, "op-1"), None);
        ledger.receipts.insert("op-1".into(), "r-1".into());
        assert_eq!(committed(&ledger, "op-1").as_deref(), Some("r-1"));
    }
}
