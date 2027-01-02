//! Each ledger in a transfer reports its own outcome. The transfer is complete only when every participant has reported committed; a
//! participant with no report leaves the transfer open.

use std::collections::BTreeMap;

use crate::transaction::outcome::Outcome;

#[derive(Debug, PartialEq, Eq)]
pub enum TransferState {
    Complete,
    Open(Vec<String>),
    Failed(Vec<String>),
}

pub fn transfer_state(
    participants: &[String],
    reports: &BTreeMap<String, Outcome>,
) -> TransferState {
    let failed: Vec<String> = participants
        .iter()
        .filter(|one| {
            matches!(
                reports.get(*one),
                Some(Outcome::Rejected { .. } | Outcome::VerifiedNotApplied)
            )
        })
        .cloned()
        .collect();
    if !failed.is_empty() {
        return TransferState::Failed(failed);
    }
    let open: Vec<String> = participants
        .iter()
        .filter(|one| !matches!(reports.get(*one), Some(Outcome::VerifiedCommitted { .. })))
        .cloned()
        .collect();
    if open.is_empty() {
        TransferState::Complete
    } else {
        TransferState::Open(open)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_silent_participant_leaves_the_transfer_open() {
        let done = Outcome::VerifiedCommitted {
            receipt: "r".into(),
        };
        let reports = BTreeMap::from([("b1".to_owned(), done.clone())]);
        let who = vec!["b1".to_owned(), "b2".to_owned()];
        assert_eq!(
            transfer_state(&who, &reports),
            TransferState::Open(vec!["b2".into()])
        );
        let mut all = reports.clone();
        all.insert("b2".into(), done);
        assert_eq!(transfer_state(&who, &all), TransferState::Complete);
    }
}
