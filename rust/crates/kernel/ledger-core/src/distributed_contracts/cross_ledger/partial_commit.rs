//! Some sides of a transfer committed and some not is a partial commit, even when the committed sides' amounts happen to balance. It is
//! named, never reported as the transfer committing.

use crate::distributed_contracts::cross_ledger::outcome_evidence::TransferState;

pub fn is_partial(state: &TransferState, any_committed: bool) -> bool {
    any_committed && !matches!(state, TransferState::Complete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_side_committed_of_two_is_partial() {
        assert!(is_partial(&TransferState::Open(vec!["b2".into()]), true));
        assert!(!is_partial(&TransferState::Complete, true));
        assert!(!is_partial(
            &TransferState::Open(vec!["b1".into(), "b2".into()]),
            false
        ));
    }
}
