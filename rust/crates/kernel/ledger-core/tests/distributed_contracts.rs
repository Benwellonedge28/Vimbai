//! Transfers between ledgers across the public face: one side committed and the other silent is partly known, never a success and never
//! a rollback.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use vimbai_ledger_core::distributed_contracts::cross_ledger::outcome_evidence::{
    transfer_state, TransferState,
};
use vimbai_ledger_core::distributed_contracts::cross_ledger::partial_commit::is_partial;
use vimbai_ledger_core::transaction::outcome::Outcome;

#[test]
fn one_committed_side_and_one_silent_side_is_partly_known() {
    let reports = BTreeMap::from([(
        "b1".to_owned(),
        Outcome::VerifiedCommitted {
            receipt: "r".into(),
        },
    )]);
    let state = transfer_state(&["b1".into(), "b2".into()], &reports);
    assert_eq!(state, TransferState::Open(vec!["b2".into()]));
    assert!(is_partial(&state, true));
}
