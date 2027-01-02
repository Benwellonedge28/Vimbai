//! A transaction across more than one ledger, each side's outcome kept. This reports; it does not coordinate a commit.

pub mod compensation_reference;
pub mod outcome_verification;
pub mod partial_commit;
pub mod participant_outcome;
pub mod participant_reference;
pub mod transaction_reference;
