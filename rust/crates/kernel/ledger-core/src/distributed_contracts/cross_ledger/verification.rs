//! Checking a transfer between ledgers against who should take part: every expected participant reports, no one else does, and the
//! transfer's state follows from their reports alone.

use std::collections::BTreeMap;

use crate::distributed_contracts::cross_ledger::outcome_evidence::{transfer_state, TransferState};
use crate::transaction::outcome::Outcome;

#[derive(Debug, PartialEq, Eq)]
pub enum TransferCheck {
    State(TransferState),
    Unexpected(Vec<String>),
}

pub fn verify_transfer(expected: &[String], reports: &BTreeMap<String, Outcome>) -> TransferCheck {
    let unexpected: Vec<String> = reports
        .keys()
        .filter(|who| !expected.contains(who))
        .cloned()
        .collect();
    if !unexpected.is_empty() {
        return TransferCheck::Unexpected(unexpected);
    }
    TransferCheck::State(transfer_state(expected, reports))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_from_a_ledger_not_in_the_transfer_is_named() {
        let reports = BTreeMap::from([("b9".to_owned(), Outcome::Unknown)]);
        assert_eq!(
            verify_transfer(&["b1".into()], &reports),
            TransferCheck::Unexpected(vec!["b9".into()])
        );
    }
}
